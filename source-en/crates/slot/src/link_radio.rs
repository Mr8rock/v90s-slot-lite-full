#[cfg(any(feature = "device", test))]
use std::{path::Path, process::Command};

use crate::link_net::Cancel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRole {
    Host,
    Join,
}

impl LinkRole {
    pub fn arg(self) -> &'static str {
        match self {
            LinkRole::Host => "host",
            LinkRole::Join => "join",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RadioFail {
    NoHost,
    Cancelled,
    Radio(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadioJob {
    Warm,
    Cool,
    Down,
}

pub trait RadioJobs: Send {
    fn ask(&mut self, job: RadioJob);

    fn warmed(&self) -> bool;
}

pub struct RadioQueue;

pub fn radio_jobs() -> Box<dyn RadioJobs> {
    Box::new(RadioQueue)
}

#[cfg(feature = "device")]
impl RadioJobs for RadioQueue {
    fn ask(&mut self, job: RadioJob) {
        if job == RadioJob::Down {crate::wlan_power::release_link();}
    }
    // Browsing the role picker does not power the driver.
    fn warmed(&self)->bool {false}
}
#[cfg(any(feature = "device", test))]
fn link_command(root: &Path, verb: &str) -> Command {
    let mut cmd = Command::new("/bin/sh");
    cmd.arg(root.join("System/slotlink.sh"))
        .arg("link")
        .arg(verb).env("AGS_LINK_RESTORE_WIFI","0");
    let log = root.join("Logs/link-network.log");
    if std::fs::metadata(&log).is_ok_and(|m| m.len() > 128 * 1024) {
        let _ = std::fs::remove_file(&log);
    }
    cmd.env("AGS_LINK_TRACE", log);
    if let Ok(band) = std::fs::read_to_string(root.join("Config/link_band.txt")) {
        cmd.env(
            "AGS_LINK_FREQ",
            if band.trim() == "2.4g" {
                "2412"
            } else {
                "5745"
            },
        );
    } else {
        cmd.env("AGS_LINK_FREQ", "2412");
    }
    cmd
}

#[cfg(feature = "device")]
pub(crate) fn up(ticket:u64, role: LinkRole, cancel: &Cancel) -> Result<(), RadioFail> {
    use std::os::unix::process::CommandExt;
    let root=std::env::var_os("SLOT_ROOT").unwrap_or_else(||"/mnt/sdcard".into());
    let root=Path::new(&root);
    let _guard=crate::wlan_power::lock();
    if cancel.is_cancelled() {
        return Err(RadioFail::Cancelled);
    }
    crate::wlan_power::enable(root,ticket).map_err(|e|RadioFail::Radio(e.to_string()))?;
    let mut child = link_command(root,role.arg()).process_group(0)
        .spawn()
        .map_err(|e| RadioFail::Radio(format!("link {} would not start: {e}", role.arg())))?;
    loop {
        if cancel.is_cancelled() || !crate::wlan_power::is_current(ticket) {
            unsafe {libc::kill(-(child.id() as i32),libc::SIGTERM);} 
            let _ = child.wait();
            return Err(RadioFail::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) if status.code() == Some(3) => return Err(RadioFail::NoHost),
            Ok(Some(status)) => {
                return Err(RadioFail::Radio(format!(
                    "link {} failed: {status}",
                    role.arg()
                )))
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => return Err(RadioFail::Radio(format!("link {}: {e}", role.arg()))),
        }
    }
}

#[cfg(not(feature = "device"))]
pub(crate) fn up(_ticket:u64,_role: LinkRole, _cancel: &Cancel) -> Result<(), RadioFail> {
    Ok(())
}


#[cfg(not(feature = "device"))]
impl RadioJobs for RadioQueue {
    fn ask(&mut self, _job: RadioJob) {}

    fn warmed(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_asks_for_its_own_subcommand() {
        assert_eq!(LinkRole::Host.arg(), "host");
        assert_eq!(LinkRole::Join.arg(), "join");
    }

    #[test]
    fn asking_for_a_job_is_never_an_error() {
        let mut jobs = radio_jobs();
        jobs.ask(RadioJob::Warm);
        jobs.ask(RadioJob::Cool);
        jobs.ask(RadioJob::Down);
    }

    fn argv(cmd: &Command) -> Vec<String> {
        std::iter::once(cmd.get_program())
            .chain(cmd.get_args())
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_link_runs_the_cards_script_through_sh() {
        let d = tempfile::tempdir().unwrap();
        let script = d.path().join("System/slotlink.sh");
        assert_eq!(
            argv(&link_command(d.path(), "host")),
            ["/bin/sh", script.to_str().unwrap(), "link", "host"]
        );
    }

    #[cfg(not(feature = "device"))]
    #[test]
    fn a_host_build_has_no_driver_left_to_load() {
        assert!(radio_jobs().warmed());
    }
}
