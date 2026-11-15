use std::path::{Path, PathBuf};
use std::process::ExitCode;

use shadowmoon_pkgcore as pkg;

fn usage() {
    println!("shadowmoon-pkg — Shadowmoon package manager");
    println!();
    println!("USAGE:");
    println!("  shadowmoon-pkg [--feed <dir>] <command>");
    println!();
    println!("COMMANDS:");
    println!("  list                       list installed packages");
    println!("  search <query>             search the feed");
    println!("  info <id>                  show versions and metadata");
    println!("  install <id>[@version]     install a package");
    println!("  upgrade [id]               upgrade one or all packages");
    println!("  remove <id>                uninstall a package");
    println!("  updates                    list available updates");
    println!();
    println!("Feed defaults to ./feed (or $SHADOWMOON_FEED).");
}

fn run(rest: &[String], feed_dir: &Path, feed: &pkg::Feed) -> Result<(), String> {
    let command = rest.first().map(|s| s.as_str()).unwrap_or("");

    match command {
        "list" => {
            let installed = pkg::list_installed();
            if installed.is_empty() {
                println!("no packages installed");
            } else {
                for rec in installed {
                    println!("{:<10} {:<10} {}", rec.id, rec.version, rec.entry);
                }
            }
        }
        "search" => {
            let query = rest.get(1).map(|s| s.to_lowercase()).unwrap_or_default();
            let mut hits = 0;
            for (id, p) in &feed.packages {
                if query.is_empty()
                    || id.to_lowercase().contains(&query)
                    || p.name.to_lowercase().contains(&query)
                {
                    println!("{:<10} {:<10} {}", id, p.latest, p.name);
                    hits += 1;
                }
            }
            if hits == 0 {
                println!("no matches");
            }
        }
        "info" => {
            let id = rest.get(1).ok_or("info needs a package id")?;
            let p = feed.packages.get(id).ok_or(format!("unknown package: {}", id))?;
            println!("id:      {}", id);
            println!("name:    {}", p.name);
            println!("latest:  {}", p.latest);
            if !p.summary.is_empty() {
                println!("summary: {}", p.summary);
            }
            println!("versions:");
            for (v, entry) in &p.versions {
                println!(
                    "  {:<10} {:>10} bytes  sha256={}  entry={}",
                    v,
                    entry.size,
                    &entry.sha256[..entry.sha256.len().min(12)],
                    entry.entry
                );
                for (dep, req) in &entry.deps {
                    println!("      dep: {} {}", dep, req);
                }
            }
            match pkg::installed_version(id) {
                Some(v) => println!("installed: {}", v),
                None => println!("installed: -"),
            }
        }
        "install" => {
            let raw = rest.get(1).ok_or("install needs a package id")?;
            let (id, version) = match raw.split_once('@') {
                Some((id, v)) => (id, Some(v)),
                None => (raw.as_str(), None),
            };
            let rec = pkg::install(feed_dir, feed, id, version)?;
            println!("installed {} {} ({})", rec.id, rec.version, rec.entry);
        }
        "upgrade" => {
            let target = rest.get(1).cloned();
            let list: Vec<(String, String, String)> = match target {
                Some(id) => {
                    let installed = pkg::installed_version(&id).ok_or(format!("{} not installed", id))?;
                    let latest = feed
                        .packages
                        .get(&id)
                        .ok_or(format!("unknown package: {}", id))?
                        .latest
                        .clone();
                    if pkg::cmp_version(&latest, &installed) == std::cmp::Ordering::Greater {
                        vec![(id, installed, latest)]
                    } else {
                        vec![]
                    }
                }
                None => pkg::check_updates(feed),
            };

            if list.is_empty() {
                println!("everything is up to date");
            }
            for (id, from, to) in list {
                let rec = pkg::install(feed_dir, feed, &id, Some(&to))?;
                println!("upgraded {} {} -> {}", rec.id, from, rec.version);
            }
        }
        "remove" => {
            let id = rest.get(1).ok_or("remove needs a package id")?;
            pkg::remove(id)?;
            println!("removed {}", id);
        }
        "updates" => {
            let list = pkg::check_updates(feed);
            if list.is_empty() {
                println!("everything is up to date");
            }
            for (id, from, to) in list {
                println!("{:<10} {} -> {}", id, from, to);
            }
        }
        other => {
            eprintln!("unknown command: {}", other);
            usage();
            return Err("unknown command".into());
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut feed_dir =
        PathBuf::from(std::env::var("SHADOWMOON_FEED").unwrap_or_else(|_| "feed".into()));
    let mut rest: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--feed" && i + 1 < args.len() {
            feed_dir = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }

    if rest.is_empty() {
        usage();
        return ExitCode::SUCCESS;
    }

    let feed = match pkg::load_feed(&feed_dir) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {}", e);
            return ExitCode::FAILURE;
        }
    };

    match run(&rest, &feed_dir, &feed) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}
