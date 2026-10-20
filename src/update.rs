use serde::Deserialize;
use tracing::warn;

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
}

pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let mut parts = v.trim().trim_start_matches('v').split(['.', '-', '+']);
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    match (parse_version(remote), parse_version(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

pub async fn check_for_updates() {
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
    else {
        return;
    };
    let res = client
        .get("https://api.github.com/repos/0xS4cha/codexion_live/releases/latest")
        .header("User-Agent", "codexion_live")
        .send()
        .await;

    if let Ok(response) = res {
        if let Ok(release) = response.json::<GithubRelease>().await {
            let current_version = env!("CARGO_PKG_VERSION");
            if is_newer(&release.tag_name, current_version) {
                warn!(
                    "A new version of codexion_live is available: {} (current: v{}). Download it here: {}",
                    release.tag_name, current_version, release.html_url
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_semantically() {
        assert!(is_newer("v1.3.0", "1.2.0"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(!is_newer("v1.2.0", "1.2.0"));
        assert!(!is_newer("v1.1.9", "1.2.0"));
        assert!(!is_newer("garbage", "1.2.0"));
        assert_eq!(parse_version("v2"), Some((2, 0, 0)));
        assert_eq!(parse_version("1.4.2-beta"), Some((1, 4, 2)));
    }
}
