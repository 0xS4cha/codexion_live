use crate::hub::Hub;
use crate::protocol::leading_timestamp;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

const FLUSH_INTERVAL: Duration = Duration::from_millis(50);
const MAX_BATCH: usize = 512;

#[derive(Clone, Debug)]
pub struct PumpOptions {
    pub auto_reset: bool,
    pub echo: bool,
}

pub async fn pump<R>(reader: R, hub: Arc<Hub>, opts: PumpOptions) -> std::io::Result<()>
where
    R: AsyncRead + Unpin,
{
    let mut lines = BufReader::new(reader).lines();
    let mut batch: Vec<String> = Vec::new();
    let mut last_ts: Option<i64> = None;
    let mut ticker = tokio::time::interval(FLUSH_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let result = loop {
        tokio::select! {
            line = lines.next_line() => match line {
                Ok(Some(line)) => {
                    if opts.echo {
                        println!("{line}");
                    }
                    if opts.auto_reset {
                        if let Some(ts) = leading_timestamp(&line) {
                            if matches!(last_ts, Some(prev) if ts < prev) {
                                hub.push_lines(std::mem::take(&mut batch));
                                hub.reset();
                                info!("Timestamp went backwards ({ts}): starting a new session.");
                            }
                            last_ts = Some(ts);
                        }
                    }
                    batch.push(line);
                    if batch.len() >= MAX_BATCH {
                        hub.push_lines(std::mem::take(&mut batch));
                    }
                }
                Ok(None) => break Ok(()),
                Err(e) => break Err(e),
            },
            _ = ticker.tick() => {
                if !batch.is_empty() {
                    hub.push_lines(std::mem::take(&mut batch));
                }
            }
        }
    };

    hub.push_lines(batch);
    result
}

pub async fn run_stdin(hub: Arc<Hub>, opts: PumpOptions) {
    if let Err(e) = pump(tokio::io::stdin(), hub.clone(), opts).await {
        warn!("Error while reading stdin: {e}");
    }
    hub.finish(None, None);
    info!("End of stdin stream.");
}

fn exit_info(status: std::io::Result<std::process::ExitStatus>) -> (Option<i32>, Option<i32>) {
    match status {
        Ok(status) => {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                (status.code(), status.signal())
            }
            #[cfg(not(unix))]
            {
                (status.code(), None)
            }
        }
        Err(_) => (None, None),
    }
}

pub async fn run_exec(
    hub: Arc<Hub>,
    command: Vec<String>,
    opts: PumpOptions,
    mut rerun: mpsc::Receiver<()>,
) {
    loop {
        hub.reset();
        info!("Running: {}", command.join(" "));
        let spawned = Command::new(&command[0])
            .args(&command[1..])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true)
            .spawn();

        let mut child = match spawned {
            Ok(child) => child,
            Err(e) => {
                error!("Failed to start {}: {e}", command[0]);
                hub.finish(Some(127), None);
                if rerun.recv().await.is_none() {
                    return;
                }
                continue;
            }
        };

        let Some(stdout) = child.stdout.take() else {
            error!("Could not capture the program output.");
            hub.finish(None, None);
            return;
        };

        let pumping = pump(stdout, hub.clone(), opts.clone());
        tokio::pin!(pumping);

        let restart = tokio::select! {
            res = &mut pumping => {
                if let Err(e) = res {
                    warn!("Error while reading program output: {e}");
                }
                false
            }
            msg = rerun.recv() => {
                if msg.is_none() {
                    return;
                }
                true
            }
        };

        if restart {
            let _ = child.kill().await;
            info!("Restarting the program.");
            continue;
        }

        let (code, signal) = exit_info(child.wait().await);
        hub.finish(code, signal);
        match (code, signal) {
            (_, Some(sig)) => warn!("Program killed by signal {sig}."),
            (Some(0), _) => info!("Program exited successfully."),
            (Some(c), _) => warn!("Program exited with code {c}."),
            _ => info!("Program exited."),
        }
        info!("Press Enter (or click Rerun in the visualizer) to run it again.");

        if rerun.recv().await.is_none() {
            return;
        }
    }
}

pub fn spawn_terminal_rerun(tx: mpsc::Sender<()>) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(tokio::io::stdin()).lines();
        while let Ok(Some(_)) = lines.next_line().await {
            let _ = tx.try_send(());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet(auto_reset: bool) -> PumpOptions {
        PumpOptions {
            auto_reset,
            echo: false,
        }
    }

    #[tokio::test]
    async fn pump_forwards_all_lines() {
        let hub = Hub::new(100);
        let input: &[u8] = b"0 1 has taken a dongle\n0 1 is compiling\n200 1 is debugging\n";
        pump(input, hub.clone(), quiet(false)).await.unwrap();
        assert_eq!(hub.history_len(), 3);
    }

    #[tokio::test]
    async fn auto_reset_starts_a_new_session() {
        let hub = Hub::new(100);
        let input: &[u8] = b"0 1 a\n100 1 b\n0 2 c\n5 2 d\n";
        pump(input, hub.clone(), quiet(true)).await.unwrap();
        let (snapshot, _rx) = hub.subscribe();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(
            snapshot[0].as_str(),
            r#"{"type":"lines","lines":["0 2 c","5 2 d"]}"#
        );
    }

    #[tokio::test]
    async fn exec_streams_program_output_and_exit_code() {
        let hub = Hub::new(100);
        let (tx, rx) = mpsc::channel(1);
        let command = vec![
            "sh".to_string(),
            "-c".to_string(),
            "echo '0 1 is compiling'; exit 3".to_string(),
        ];
        let task = tokio::spawn(run_exec(hub.clone(), command, quiet(false), rx));
        let mut eof = None;
        for _ in 0..100 {
            tokio::time::sleep(Duration::from_millis(20)).await;
            let (snapshot, _rx) = hub.subscribe();
            if let Some(last) = snapshot.iter().find(|f| f.contains("eof")) {
                eof = Some(last.to_string());
                break;
            }
        }
        drop(tx);
        let _ = task.await;
        assert_eq!(
            eof.as_deref(),
            Some(r#"{"type":"eof","code":3,"signal":null}"#)
        );
        assert_eq!(hub.history_len(), 1);
    }
}
