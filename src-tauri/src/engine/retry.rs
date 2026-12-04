//! When to try again, how long to wait, and what to tell the user.

use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NotFound,
    Denied,
    Server,
    Connect,
    Lost,
    DiskFull,
    NotWritable,
    Convert,
}

impl Failure {
    /// The wording shown in the row.
    pub fn message(self) -> &'static str {
        match self {
            Failure::NotFound => "Link not found",
            Failure::Denied => "Access denied",
            Failure::Server => "Server error",
            Failure::Connect => "No connection",
            Failure::Lost => "Connection lost",
            Failure::DiskFull => "Disk full",
            Failure::NotWritable => "Folder not writable",
            Failure::Convert => "Could not convert",
        }
    }

    /// Network trouble is worth another try. Problems on this computer are not.
    pub fn retryable(self) -> bool {
        matches!(self, Failure::Connect | Failure::Lost)
    }
}

/// What a server reply means, and whether to try again.
/// Retries: 408, 429 and every 5xx. No retry for other 4xx replies.
pub fn for_status(status: u16) -> (Failure, bool) {
    match status {
        404 | 410 => (Failure::NotFound, false),
        401 | 403 => (Failure::Denied, false),
        408 | 429 => (Failure::Server, true),
        500..=599 => (Failure::Server, true),
        _ => (Failure::Server, false),
    }
}

/// Wait before try number `failures + 1`: 2, 8, then 30 seconds.
pub fn delay(failures: u32) -> Duration {
    Duration::from_secs(match failures {
        0 | 1 => 2,
        2 => 8,
        _ => 30,
    })
}

/// `failures` counts tries that have failed so far, including the latest.
pub fn should_retry(retryable: bool, failures: u32, retries: u32) -> bool {
    retryable && failures <= retries
}

/// Turns a file error into a failure the user can act on.
pub fn for_io(err: &std::io::Error) -> Failure {
    // 112 and 39 are "disk full" on Windows, 28 on Mac and Linux.
    let full = matches!(err.raw_os_error(), Some(112) | Some(39) | Some(28));
    if full {
        Failure::DiskFull
    } else {
        Failure::NotWritable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_two_eight_thirty() {
        assert_eq!(delay(1).as_secs(), 2);
        assert_eq!(delay(2).as_secs(), 8);
        assert_eq!(delay(3).as_secs(), 30);
        assert_eq!(delay(7).as_secs(), 30);
    }

    #[test]
    fn retries_the_right_replies() {
        for s in [408, 429, 500, 502, 503, 504, 599] {
            assert!(for_status(s).1, "{s} should retry");
        }
        for s in [400, 401, 403, 404, 405, 410, 418, 451] {
            assert!(!for_status(s).1, "{s} should not retry");
        }
    }

    #[test]
    fn wording() {
        assert_eq!(for_status(404).0.message(), "Link not found");
        assert_eq!(for_status(403).0.message(), "Access denied");
        assert_eq!(for_status(401).0.message(), "Access denied");
        assert_eq!(for_status(503).0.message(), "Server error");
        assert_eq!(Failure::Lost.message(), "Connection lost");
        assert_eq!(Failure::DiskFull.message(), "Disk full");
        assert_eq!(Failure::Convert.message(), "Could not convert");
    }

    #[test]
    fn stops_after_the_allowed_retries() {
        assert!(should_retry(true, 1, 3));
        assert!(should_retry(true, 3, 3));
        assert!(!should_retry(true, 4, 3));
        assert!(!should_retry(true, 1, 0));
        assert!(!should_retry(false, 1, 3));
    }

    #[test]
    fn disk_full_is_recognised() {
        assert_eq!(for_io(&std::io::Error::from_raw_os_error(28)), Failure::DiskFull);
        assert_eq!(for_io(&std::io::Error::from_raw_os_error(112)), Failure::DiskFull);
        assert!(!Failure::DiskFull.retryable());
        assert!(Failure::Lost.retryable());
    }
}
