use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "codexion_live", version)]
#[command(
    about = "A bridge reading a codexion log (stdin or a spawned program) and broadcasting it to WebSockets"
)]
#[command(
    after_help = "Examples:\n  ./codexion_live -- ./codexion 4 800 200 200 200 5 0 fifo\n  ./codexion 4 800 200 200 200 5 0 fifo | ./codexion_live\n  tail -f logs.txt | ./codexion_live --auto-reset"
)]
pub struct Cli {
    #[arg(short, long, default_value_t = 8080, env = "PORT")]
    pub port: u16,

    #[arg(long, default_value = "127.0.0.1", env = "HOST")]
    pub host: String,

    #[arg(short, long, default_value_t = 10000)]
    pub max_history: usize,

    #[arg(
        long,
        help = "Start a new session when a timestamp goes backwards (useful when piping several runs)"
    )]
    pub auto_reset: bool,

    #[arg(short, long, help = "Do not echo log lines to stdout")]
    pub quiet: bool,

    #[arg(long, help = "Skip the GitHub release check")]
    pub no_update_check: bool,

    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "COMMAND",
        help = "Program to run and stream (put it after --). Press Enter or use the visualizer to rerun it"
    )]
    pub command: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exec_command_after_double_dash() {
        let cli = Cli::parse_from([
            "codexion_live",
            "-p",
            "9000",
            "--",
            "./codexion",
            "4",
            "800",
            "fifo",
        ]);
        assert_eq!(cli.port, 9000);
        assert_eq!(cli.command, vec!["./codexion", "4", "800", "fifo"]);
    }

    #[test]
    fn defaults_to_stdin_mode() {
        let cli = Cli::parse_from(["codexion_live", "--auto-reset"]);
        assert!(cli.command.is_empty());
        assert!(cli.auto_reset);
        assert_eq!(cli.max_history, 10000);
    }
}
