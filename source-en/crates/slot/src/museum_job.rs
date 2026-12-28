use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

pub(crate) const COLUMNS: usize = 4;
pub(crate) const ROWS: usize = 3;
pub(crate) const PAGE_SIZE: usize = COLUMNS * ROWS;

pub(crate) struct Job {
    child: Option<Child>,
    messages: Receiver<String>,
    stage: std::sync::Arc<Stage>,
    preparing: Option<Receiver<io::Result<Vec<(usize, String)>>>>,
    root: PathBuf,
    #[cfg(windows)]
    address: Option<Ipv4Addr>,
    games: Vec<Game>,
    pub screen: Screen,
    pub cursor: usize,
    send: bool,
    question: Option<&'static str>,
    pub rows: Vec<String>,
    pub finished: bool,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Screen {
    Status,
    Games,
    Direction,
}

pub(crate) struct Game {
    pub cart: slot_store::Cart,
    pub selected: bool,
    name: Option<String>,
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        for entry in fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let _ = fs::remove_file(entry.path());
        }
        let _ = fs::remove_dir(&self.0);
    }
}

impl Job {
    pub fn start(root: &Path, mut carts: Vec<slot_store::Cart>, address: Option<Ipv4Addr>) -> io::Result<Self> {
        #[cfg(not(windows))]
        let _ = address;
        carts.sort_by_cached_key(|cart| slot_store::sort_key(&cart.stem));
        carts.dedup_by(|a, b| a.rom == b.rom);
        let mut counts = std::collections::HashMap::new();
        for cart in &carts {
            *counts.entry(cart.stem.to_lowercase()).or_insert(0) += 1;
        }
        let games: Vec<_> = carts
            .into_iter()
            .filter(|cart| counts[&cart.stem.to_lowercase()] == 1)
            .map(|cart| Game {
                cart,
                selected: false,
                name: None,
            })
            .collect();
        if games.is_empty() {
            return Err(io::Error::other("No distinguishable GBA games found"));
        }
        let dir = std::env::temp_dir();
        let stage = (0..256)
            .find_map(|n| {
                let p = dir.join(format!("slot-museum-{}-{n}", std::process::id()));
                match fs::create_dir(&p) {
                    Ok(()) => Some(Ok(Stage(p))),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => None,
                    Err(e) => Some(Err(e)),
                }
            })
            .ok_or_else(|| io::Error::other("Cannot create temp directory"))??;
        let (_, messages) = channel();
        Ok(Self {
            child: None,
            messages,
            stage: std::sync::Arc::new(stage),
            preparing: None,
            root: root.into(),
            #[cfg(windows)]
            address,
            games,
            screen: Screen::Games,
            cursor: 0,
            send: false,
            question: None,
            rows: vec!["Starting transfer service…".into()],
            finished: false,
        })
    }
    fn listen(&mut self) -> io::Result<()> {
        let root = &self.root;
        fs::create_dir_all(root.join("Logs"))?;
        let log = OpenOptions::new()
            .append(true)
            .create(true)
            .open(root.join("Logs/ayaspace.log"))?;
        #[cfg(not(windows))]
        let mut command = {
            let mut command = Command::new("/bin/sh");
            command.arg(root.join("System/ayaspace/run.sh")).arg(root);
            command
        };
        #[cfg(windows)]
        let mut command = self.windows_command()?;
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let mut child = command
            .arg(&self.stage.0)
            .arg("batch")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()?;
        let output = child.stdout.take().unwrap();
        let (tx, messages) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        self.child = Some(child);
        self.messages = messages;
        self.screen = Screen::Status;
        self.rows = vec!["Starting pairing…".into()];
        Ok(())
    }

    #[cfg(windows)]
    fn windows_command(&self) -> io::Result<Command> {
        use std::os::windows::process::CommandExt;

        let ip = self.address.ok_or_else(|| io::Error::other("Select the PC's LAN IP first"))?;
        let home = std::env::current_exe()?.with_file_name("vendor").join("ayaspace");
        let java = home.join("runtime/bin/java.exe");
        let jar = home.join("museum.jar");
        if !java.is_file() || !jar.is_file() {
            return Err(io::Error::other("Fully extract the desktop vendor directory"));
        }
        let mut command = Command::new(java);
        command
            .creation_flags(0x08000000)
            .args(["-Xms8m", "-Xmx256m", "-XX:+UseSerialGC", "-Dfile.encoding=UTF-8"])
            .arg(format!("-Dslot.bindAddress={ip}"))
            .args([
                "--add-exports=java.base/sun.security.tools.keytool=ALL-UNNAMED",
                "--add-exports=java.base/sun.security.x509=ALL-UNNAMED",
                "-jar",
            ])
            .arg(jar)
            .arg(self.root.join("Config/ayaspace"));
        Ok(command)
    }
    pub fn page(&self) -> &[Game] {
        let start = self.cursor / PAGE_SIZE * PAGE_SIZE;
        &self.games[start..(start + PAGE_SIZE).min(self.games.len())]
    }
    pub fn count(&self) -> usize {
        self.games.iter().filter(|g| g.selected).count()
    }
    pub fn len(&self) -> usize {
        self.games.len()
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    fn reply(&mut self, value: &str) -> io::Result<()> {
        let input = self
            .child
            .as_mut()
            .and_then(|p| p.stdin.as_mut())
            .ok_or_else(|| io::Error::other("Connection closed"))?;
        writeln!(input, "{value}")?;
        input.flush()
    }
    pub fn display(&self) -> (String, Vec<String>, usize) {
        let count = self.games.iter().filter(|g| g.selected).count();
        match self.screen {
            Screen::Games => {
                let page = self.cursor / PAGE_SIZE * PAGE_SIZE;
                let rows = self
                    .games
                    .iter()
                    .skip(page)
                    .take(PAGE_SIZE)
                    .map(|g| format!("{} {}", if g.selected { "[√]" } else { "[ ]" }, g.cart.stem))
                    .collect();
                (
                    format!("{count} selected · A Select · START Pair"),
                    rows,
                    self.cursor - page,
                )
            }
            Screen::Direction => (
                format!("{count} selected · Choose direction"),
                vec![
                    "Receive · AYASpace → Local".into(),
                    "Sync · Local → AYASpace".into(),
                ],
                self.cursor,
            ),
            Screen::Status => ("Transfer saves with AYASpace".into(), self.rows.clone(), 0),
        }
    }
    pub fn move_focus(&mut self, dx: isize, dy: isize) {
        if self.screen == Screen::Direction {
            if dy != 0 {
                self.cursor = 1 - self.cursor;
            }
            return;
        }
        if self.screen != Screen::Games {
            return;
        }
        let n = self.games.len();
        let row = self.cursor / COLUMNS;
        if dx != 0 {
            let left = row * COLUMNS;
            let right = (left + COLUMNS - 1).min(n - 1);
            self.cursor = self.cursor.saturating_add_signed(dx).clamp(left, right);
        } else {
            let next = row.saturating_add_signed(dy).min((n - 1) / COLUMNS);
            if next != row {
                self.cursor = (next * COLUMNS + self.cursor % COLUMNS).min(n - 1);
            }
        }
    }
    pub fn letter(&mut self, forward: bool) {
        if self.screen != Screen::Games {
            return;
        }
        let initial = |i: usize| slot_store::initial(&self.games[i].cart.stem);
        let here = initial(self.cursor);
        let n = self.games.len();
        for d in 1..n {
            let i = if forward {
                (self.cursor + d) % n
            } else {
                (self.cursor + n - d) % n
            };
            let other = initial(i);
            if other != here {
                self.cursor = i;
                while self.cursor > 0 && initial(self.cursor - 1) == other {
                    self.cursor -= 1;
                }
                break;
            }
        }
    }
    pub fn next(&mut self) -> io::Result<()> {
        if self.screen == Screen::Games && self.count() > 0 {
            self.prepare(true)?;
        }
        Ok(())
    }
    pub fn back_to_games(&mut self) -> bool {
        if self.screen != Screen::Direction {
            return false;
        }
        self.stop_child();
        self.screen = Screen::Games;
        self.cursor = self.games.iter().position(|g| g.selected).unwrap_or(0);
        true
    }
    fn prepare(&mut self, fingerprinting: bool) -> io::Result<()> {
        let chosen: Vec<_> = self
            .games
            .iter()
            .enumerate()
            .filter(|(_, g)| g.selected)
            .map(|(i, g)| (i, g.cart.stem.clone(), g.cart.rom.clone()))
            .collect();
        let stage = self.stage.clone();
        let root = self.root.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let result = (|| {
                let mut names = Vec::new();
                let mut selection = String::new();
                let mut fingerprints = std::collections::HashSet::new();
                for (i, stem, rom) in chosen {
                    if std::sync::Arc::strong_count(&stage) == 1 {
                        return Err(io::Error::other("Cancelled"));
                    }
                    if !fingerprinting {
                        let raw = crate::phone_transfer::outgoing(&root, &stem).map_err(|e| {
                            io::Error::other(format!("Save for {} cannot be read: {e}", stem))
                        })?;
                        fs::write(stage.0.join(format!("{i}.out")), raw)?;
                        continue;
                    }
                    crate::phone_transfer::recover(&root, &stem, &rom)?;
                    let name = crate::phone_transfer::exchange_name(&rom)?;
                    if !fingerprints.insert(name.clone()) {
                        return Err(io::Error::other(
                            "Selected carts contain duplicate ROMs; pick one per version",
                        ));
                    }
                    let (sha, size) = name.trim_end_matches(".sav").split_once('-').unwrap();
                    selection.push_str(&format!("{i} {sha} {size}\n"));
                    names.push((i, name));
                }
                if fingerprinting {
                    fs::write(stage.0.join("selection"), selection)?;
                }
                Ok(names)
            })();
            let _ = tx.send(result);
        });
        self.preparing = Some(rx);
        self.screen = Screen::Status;
        self.rows = vec![if fingerprinting {
            "Reading selected ROMs…"
        } else {
            "Reading selected saves…"
        }
        .into()];
        Ok(())
    }
    pub fn approve(&mut self) -> io::Result<()> {
        if self.screen == Screen::Games {
            self.games[self.cursor].selected = !self.games[self.cursor].selected;
            return Ok(());
        }
        if self.screen == Screen::Direction {
            self.send = self.cursor == 1;
            if self.send {
                return self.prepare(false);
            }
            self.reply("RECEIVE")?;
            self.screen = Screen::Status;
            self.rows = vec!["Checking selected games…".into()];
            return Ok(());
        }
        if let Some(q) = self.question.take() {
            self.reply(q)?;
            self.rows = vec!["Waiting for AYASpace…".into()];
        }
        Ok(())
    }
    pub fn poll(&mut self) -> io::Result<()> {
        if self.finished {
            return Ok(());
        }
        if let Some(rx) = self.preparing.as_ref() {
            match rx.try_recv() {
                Ok(result) => {
                    self.preparing = None;
                    for (i, name) in result? {
                        self.games[i].name = Some(name);
                    }
                    if self.child.is_none() {
                        self.listen()?;
                    } else {
                        self.reply("SEND")?;
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    return Err(io::Error::other("Reading selected games interrupted"))
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.child.is_none() {
            return Ok(());
        }
        let line = match self.messages.try_recv() {
            Ok(s) => s,
            Err(TryRecvError::Empty) => return Ok(()),
            Err(TryRecvError::Disconnected) => {
                return Err(io::Error::other("Service stopped; see Logs/ayaspace.log"))
            }
        };
        let Some((kind, value)) = line.split_once('\t') else {
            return Ok(());
        };
        match kind {
            "SELECT" => {
                self.screen = Screen::Direction;
                self.cursor = 0;
                self.question = None;
            }
            "WIFI" => self.rows = vec![value.into()],
            "RECONNECT" => {
                self.screen = Screen::Status;
                self.rows = vec![
                    "Selection and direction kept".into(),
                    "Sync back to device in AYASpace, then connect".into(),
                    value.into(),
                ];
            }
            "ADDRESS" => {
                self.rows = vec![
                    "Choose \"Enter address manually\" in AYASpace".into(),
                    value.into(),
                    "Waiting for connection (90 s)".into(),
                ]
            }
            "PAIR" if value.is_ascii() && value.len() == 39 => {
                self.question = Some("PAIR");
                self.rows = vec![
                    "Verify the pairing code on both devices".into(),
                    value[..19].into(),
                    value[20..].into(),
                    "Press A once they match".into(),
                ];
            }
            "PLAN" => {
                self.question = Some("PLAN");
                self.rows = vec![
                    format!(
                        "{} selected",
                        self.games.iter().filter(|g| g.selected).count()
                    ),
                    if self.send {
                        "Slot → AYASpace: replace peer progress"
                    } else {
                        "AYASpace → Slot: back up then replace local progress"
                    }
                    .into(),
                    "Check direction and game, then press A".into(),
                ];
            }
            "APPLY" if !self.send => {
                let i: usize = value.parse().map_err(io::Error::other)?;
                let g = self
                    .games
                    .get(i)
                    .filter(|g| g.selected)
                    .ok_or_else(|| io::Error::other("Game not in selection"))?;
                crate::phone_transfer::import_staged(
                    &self.root,
                    &g.cart.stem,
                    g.name
                        .as_deref()
                        .ok_or_else(|| io::Error::other("Missing ROM fingerprint"))?,
                    &self.stage.0.join(format!("{i}.in")),
                )?;
                self.reply("APPLY")?;
                self.rows = vec!["Local save written; waiting for peer".into()];
            }
            "GAME_ERROR" => {
                let (id, why) = value
                    .split_once(' ')
                    .ok_or_else(|| io::Error::other("Invalid game index"))?;
                let g = self
                    .games
                    .get(id.parse::<usize>().map_err(io::Error::other)?)
                    .filter(|g| g.selected)
                    .ok_or_else(|| io::Error::other("Invalid game index"))?;
                self.rows = vec![g.cart.stem.clone(), why.into(), "Batch check stopped".into()];
                self.finished = true;
            }
            "DONE" | "ERROR" => {
                self.rows = value
                    .chars()
                    .collect::<Vec<_>>()
                    .chunks(22)
                    .map(|r| r.iter().collect())
                    .collect();
                self.finished = true;
            }
            _ => return Err(io::Error::other("Transfer service responded abnormally")),
        }
        Ok(())
    }
}
impl Job {
    fn stop_child(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        #[cfg(unix)]
        if matches!(child.try_wait(), Ok(None)) {
            // The wrapper and its foreground workers form a private process group.
            unsafe {
                libc::kill(-(child.id() as i32), libc::SIGTERM);
            }
        }
        #[cfg(not(unix))]
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop_child();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cart(name: &str) -> slot_store::Cart {
        slot_store::Cart {
            platform: slot_store::Platform::Gba,
            stem: name.into(),
            rom: PathBuf::from(format!("{name}.gba")),
            label: None,
            title: "HEADER".into(),
            code: String::new(),
            shell: None,
        }
    }
    #[test]
    fn crosses_twelve_game_pages_and_clamps_in_the_last_row() {
        let games = (0..14).map(|i| cart(&format!("Game {i:02}"))).collect();
        let mut job = Job::start(&std::env::temp_dir(), games, None).unwrap();
        assert_eq!(job.page().len(), 12);
        job.move_focus(3, 0);
        job.move_focus(1, 0);
        assert_eq!(job.cursor, 3);
        job.move_focus(0, 1);
        job.move_focus(0, 1);
        assert_eq!(job.cursor, 11);
        job.approve().unwrap();
        job.move_focus(0, 1);
        assert_eq!(job.cursor, 13);
        assert_eq!(job.page().len(), 2);
        job.approve().unwrap();
        job.move_focus(0, -1);
        assert_eq!(job.cursor, 9);
        assert!(job.page()[11].selected);
        assert_eq!(job.count(), 2);
    }

    #[test]
    fn start_fingerprints_only_checked_games_before_listening() {
        let tmp = tempfile::tempdir().unwrap();
        let mut first = cart("Aladdin");
        first.rom = tmp.path().join("a.gba");
        fs::write(&first.rom, b"abc").unwrap();
        let mut second = cart("Pokemon");
        second.rom = tmp.path().join("missing.gba");
        let mut job = Job::start(tmp.path(), vec![second, first], None).unwrap();
        job.approve().unwrap();
        job.next().unwrap();
        let selected = job.preparing.as_ref().unwrap()
            .recv_timeout(std::time::Duration::from_secs(4)).unwrap().unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(fs::read_to_string(job.stage.0.join("selection")).unwrap(),
                   "0 a9993e364706816aba3e25717850c26c9cd0d89d 3\n");
        assert!(job.child.is_none() && !tmp.path().join("Logs").exists());
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "run from the packaged PC folder with its vendor directory and an active LAN"]
    fn desktop_launcher_listens_on_the_selected_ip() {
        use std::net::TcpStream;
        use std::time::{Duration, Instant};

        let tmp = tempfile::tempdir().unwrap();
        let mut game = cart("Pairing Test");
        game.rom = tmp.path().join("sample.gba");
        fs::write(&game.rom, b"test ROM").unwrap();
        let address = crate::desktop_network::transfer_addresses().unwrap()[0];
        let mut job = Job::start(tmp.path(), vec![game], Some(address)).unwrap();
        job.approve().unwrap();
        job.next().unwrap();
        let deadline = Instant::now() + Duration::from_secs(12);
        let endpoint = loop {
            job.poll().unwrap();
            if let Some(endpoint) = job.rows.iter().find_map(|row| row.parse::<std::net::SocketAddr>().ok()) {
                break endpoint;
            }
            assert!(!job.finished && Instant::now() < deadline, "{:?}", job.rows);
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(endpoint.ip(), std::net::IpAddr::V4(address));
        let _peer = TcpStream::connect_timeout(&endpoint, Duration::from_secs(2)).unwrap();
    }
    #[test]
    fn grid_is_before_pairing_and_keeps_checks_across_initials() {
        let games = [
            "Zelda",
            "Pokemon",
            "Aladdin",
            "Prince of Persia",
            "Aero",
            "Kirby",
            "Mario",
            "Metroid",
        ]
        .iter()
        .map(|s| cart(s))
        .collect();
        let path = std::env::temp_dir();
        let mut job = Job::start(&path, games, None).unwrap();
        assert!(job.screen == Screen::Games && job.child.is_none());
        assert_eq!(
            job.games
                .iter()
                .map(|g| slot_store::initial(&g.cart.stem))
                .collect::<String>(),
            "AAB BMSXY".replace(' ', "")
        );
        job.next().unwrap();
        assert!(job.child.is_none());
        job.approve().unwrap();
        job.move_focus(1, 0);
        assert_eq!(job.cursor, 1);
        job.move_focus(0, 1);
        assert_eq!(job.cursor, 5);
        job.letter(false);
        assert_eq!(job.cursor, 4);
        job.letter(true);
        assert_eq!(job.cursor, 5);
        job.letter(true);
        job.letter(true);
        assert_eq!(job.cursor, 7);
        job.approve().unwrap();
        assert_eq!(job.count(), 2);
        job.letter(true);
        assert_eq!(job.cursor, 0);
        assert!(job.page()[0].selected);
        job.letter(false);
        assert_eq!(job.cursor, 7);
        assert!(job.page()[7].selected);
        job.poll().unwrap();
        assert!(job.child.is_none());
    }
}
