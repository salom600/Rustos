// =============================================================================
// rustos-ui — Familiar Windows/Linux UX layer for RustOS
// =============================================================================
// This is the "deceptive interface" the brief asked for.  It presents the
// RustOS experience using terminology that Windows and Linux users are
// already familiar with:
//
//   • "My Computer"      → / (root)
//   • "C:"              → /mnt/c (the Redox root is exposed as C: for Win users)
//   • "Control Panel"   → /scheme/settings
//   • "Device Manager"  → /scheme/drivers
//   • "Add/Remove Programs" → rustos-store
//   • "Task Manager"    → /scheme/process
//   • "Command Prompt"  → cosmic-term (or fish)
//   • "PowerShell"      → nushell
//   • "Explorer"        → cosmic-files
//   • "Registry Editor" → /etc/rustos (our config store)
//
// The shell wrapper `rustos-ui` intercepts these commands and routes them
// to the actual RustOS equivalents.  A Windows user typing "cmd" gets a
// terminal; a Linux user typing "ls /" gets the same answer as on Linux.
// =============================================================================

use std::collections::HashMap;
use std::process::Command;

fn windows_aliases() -> HashMap<&'static str, Vec<&'static str>> {
    let mut m = HashMap::new();
    m.insert("cmd",           vec!["cosmic-term"]);
    m.insert("powershell",   vec!["nushell"]);
    m.insert("explorer",     vec!["cosmic-files"]);
    m.insert("explorer.exe", vec!["cosmic-files"]);
    m.insert("notepad",      vec!["cosmic-edit"]);
    m.insert("notepad.exe",  vec!["cosmic-edit"]);
    m.insert("calc",         vec!["rustos-calc"]);
    m.insert("mspaint",      vec!["rustos-paint"]);
    m.insert("taskmgr",      vec!["btm"]);
    m.insert("regedit",      vec!["vi", "/etc/rustos/registry.toml"]);
    m.insert("control",      vec!["rustos-settings"]);
    m.insert("appwiz.cpl",   vec!["rustos-store", "list"]);
    m.insert("devmgmt.msc",  vec!["driver-shim", "list", "linux"]);
    m.insert("services.msc", vec!["procs"]);
    m.insert("winver",       vec!["cat", "/etc/os-release"]);
    m.insert("systeminfo",   vec!["uname", "-a"]);
    m.insert("ipconfig",    vec!["ifconfig"]);
    m.insert("ping",         vec!["ping"]);
    m.insert("tracert",      vec!["traceroute"]);
    m.insert("nslookup",    vec!["nslookup"]);
    m.insert("tasklist",     vec!["procs"]);
    m.insert("shutdown",     vec!["shutdown"]);
    m.insert("reboot",       vec!["reboot"]);
    m.insert("logoff",       vec!["logout"]);
    m.insert("dir",          vec!["eza", "--icons"]);
    m.insert("copy",         vec!["cp"]);
    m.insert("del",          vec!["rm"]);
    m.insert("move",         vec!["mv"]);
    m.insert("ren",          vec!["mv"]);
    m.insert("cd..",         vec!["cd", ".."]);
    m.insert("cls",          vec!["clear"]);
    m.insert("echo",         vec!["echo"]);
    m.insert("type",         vec!["bat"]);
    m.insert("find",         vec!["rg"]);
    m.insert("findstr",      vec!["rg"]);
    m.insert("more",         vec!["less"]);
    m.insert("sort",         vec!["sort"]);
    m.insert("help",         vec!["man"]);
    m
}

fn linux_aliases() -> HashMap<&'static str, Vec<&'static str>> {
    let mut m = HashMap::new();
    m.insert("ls",           vec!["eza", "--icons"]);
    m.insert("ll",           vec!["eza", "-la", "--icons"]);
    m.insert("la",           vec!["eza", "-a", "--icons"]);
    m.insert("cat",          vec!["bat"]);
    m.insert("find",         vec!["fd"]);
    m.insert("grep",        vec!["rg"]);
    m.insert("ps",           vec!["procs"]);
    m.insert("top",          vec!["btm"]);
    m.insert("htop",         vec!["btm"]);
    m.insert("df",           vec!["dust"]);
    m.insert("du",           vec!["dust"]);
    m.insert("cd",           vec!["zoxide"]);
    m.insert("vim",          vec!["helix"]);
    m.insert("vi",           vec!["helix"]);
    m.insert("nano",         vec!["cosmic-edit"]);
    m.insert("gedit",        vec!["cosmic-edit"]);
    m.insert("kate",         vec!["cosmic-edit"]);
    m.insert("code",         vec!["helix"]);
    m.insert("firefox",      vec!["rustos-browser"]);
    m.insert("chrome",       vec!["rustos-browser"]);
    m.insert("chromium",     vec!["rustos-browser"]);
    m.insert("nautilus",     vec!["cosmic-files"]);
    m.insert("thunar",       vec!["cosmic-files"]);
    m.insert("dolphin",      vec!["cosmic-files"]);
    m.insert("gnome-terminal", vec!["cosmic-term"]);
    m.insert("konsole",      vec!["cosmic-term"]);
    m.insert("xterm",        vec!["cosmic-term"]);
    m.insert("apt",          vec!["rustos-store", "install"]);
    m.insert("apt-get",      vec!["rustos-store", "install"]);
    m.insert("dnf",          vec!["rustos-store", "install"]);
    m.insert("pacman",       vec!["rustos-store", "install"]);
    m.insert("zypper",       vec!["rustos-store", "install"]);
    m.insert("snap",         vec!["rustos-store", "install"]);
    m.insert("flatpak",      vec!["rustos-store", "install"]);
    m.insert("ifconfig",     vec!["ip", "addr"]);
    m.insert("iptables",     vec!["echo", "[firewall config: see /etc/rustos/firewall.toml]"]);
    m.insert("systemctl",    vec!["echo", "[services: use 'procs' or 'btm']"]);
    m.insert("journalctl",   vec!["cat", "/var/log/system.log"]);
    m.insert("dmesg",        vec!["dmesg"]);
    m.insert("uname",        vec!["uname"]);
    m.insert("whoami",       vec!["whoami"]);
    m.insert("sudo",         vec!["sudo"]);
    m.insert("su",           vec!["su"]);
    m
}

fn resolve(cmd: &str) -> Option<Vec<&'static str>> {
    if let Some(v) = windows_aliases().get(cmd) {
        return Some(v.clone());
    }
    if let Some(v) = linux_aliases().get(cmd) {
        return Some(v.clone());
    }
    None
}

fn usage() {
    eprintln!("rustos-ui — Familiar Windows/Linux UX layer for RustOS");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  rustos-ui <command> [args...]    Run a Windows/Linux command");
    eprintln!("  rustos-ui --list-windows         List Windows command aliases");
    eprintln!("  rustos-ui --list-linux           List Linux command aliases");
    eprintln!();
    eprintln!("This wrapper lets Windows users type 'cmd' to get a terminal,");
    eprintln!("'notepad' to get a text editor, 'explorer' to get the file manager.");
    eprintln!("Linux users can type 'ls', 'cat', 'grep', 'apt install X' and get");
    eprintln!("the Rust-native equivalents (eza, bat, ripgrep, rustos-store).");
}

fn print_aliases(map: &HashMap<&str, Vec<&str>>, title: &str) {
    println!("{title}");
    println!("{}", "=".repeat(60));
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|&(k, _)| k);
    for (k, v) in entries {
        println!("  {:<20} -> {}", k, v.join(" "));
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() < 2 {
        usage();
        std::process::exit(2);
    }

    if argv[1] == "--list-windows" {
        print_aliases(&windows_aliases(), "Windows command aliases");
        return;
    }
    if argv[1] == "--list-linux" {
        print_aliases(&linux_aliases(), "Linux command aliases");
        return;
    }

    let cmd = argv[1].as_str();
    let rest = &argv[2..];

    let resolved = match resolve(cmd) {
        Some(v) => v,
        None => {
            // Pass through — maybe it's a native command, or on PATH.
            let status = Command::new(cmd).args(rest).status();
            std::process::exit(status.map(|s| s.code().unwrap_or(1)).unwrap_or(127));
        }
    };

    let mut iter = resolved.into_iter();
    let bin = iter.next().unwrap();
    let mut full_args: Vec<String> = iter.map(String::from).collect();
    full_args.extend(rest.iter().cloned());

    let status = Command::new(bin).args(&full_args).status();
    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(0)),
        Err(e) => {
            eprintln!("[rustos-ui] Cannot run '{bin}': {e}");
            eprintln!("[rustos-ui] (Is the underlying tool installed? Try: rustos-store install {bin})");
            std::process::exit(127);
        }
    }
}
