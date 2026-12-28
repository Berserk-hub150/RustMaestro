use std::{env, process::Command};
type R<T = String> = Result<T, Box<dyn std::error::Error>>;
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../usage.txt"));
        return;
    }
    match run(&args) {
        Ok(s) => println!("{}", s),
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1)
        }
    }
}
fn arg(a: &[String], i: usize) -> R<&str> {
    Ok(a.get(i)
        .filter(|v| !v.trim().is_empty())
        .ok_or("Missing input. See --help")?)
}
#[allow(dead_code)]
fn call(tool: &str, args: &[&str]) -> R {
    let out = Command::new(tool)
        .args(args)
        .output()
        .map_err(|e| format!("{tool}: {e}"))?;
    let msg = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(format!("{tool} {}: {msg}", out.status).into());
    }
    Ok(if msg.trim().is_empty() {
        format!("{tool} completed")
    } else {
        msg
    })
}
#[cfg(test)]
mod basic {
    use super::*;
    #[test]
    fn missing_input() {
        assert!(arg(&[], 1).is_err());
        assert!(arg(&[" ".into()], 0).is_err())
    }
    #[test]
    fn unknown() {
        assert!(run(&["invalid-action".into()]).is_err())
    }
}

fn run(a: &[String]) -> R {
    if !matches!(a[0].as_str(), "run" | "preview") {
        return Err("Use run or preview".into());
    }
    let plan = arg(a, 1)?;
    let mut steps = vec![];
    for line in plan.lines() {
        let (k, v) = line.split_once(' ').ok_or("Expected action and value")?;
        if v.trim().is_empty() {
            return Err("Missing block value".into());
        }
        validate(k, v)?;
        steps.push((k, v))
    }
    if a[0] == "preview" {
        return Ok(format!("{} valid blocks\n{plan}", steps.len()));
    }
    let mut log = String::new();
    for (i, (k, v)) in steps.into_iter().enumerate() {
        let result = execute(k, v).map_err(|e| format!("{log}Block {} ({k}): {e}", i + 1))?;
        log += &format!("{}  {k}  {result}\n", i + 1)
    }
    Ok(log)
}
#[test]
fn invalid_plan() {
    assert!(run(&["preview".into(), "bogus v".into()]).is_err());
    assert!(run(&["run".into(), "missing".into()]).is_err())
}

fn validate(k: &str, v: &str) -> R<()> {
    match k {
        "wait" if v.parse::<u64>()? <= 60000 => Ok(()),
        "app" | "notify" | "copy" => Ok(()),
        "url" if v.starts_with("https://") => Ok(()),
        "shortcut" if matches!(v, "a" | "c" | "v" | "s" | "f" | "t") => Ok(()),
        _ => Err(format!("Invalid block: {k} {v}").into()),
    }
}
fn execute(k: &str, v: &str) -> R {
    let script = match k {
        "app" => return call("open", &["-a", v]),
        "url" => return call("open", &[v]),
        "wait" => {
            std::thread::sleep(std::time::Duration::from_millis(v.parse()?));
            return Ok("done".into());
        }
        "notify" => "display notification (item 1 of argv) with title \"RustMaestro\"",
        "copy" => "set the clipboard to (item 1 of argv)",
        "shortcut" => {
            "tell application \"System Events\" to keystroke (item 1 of argv) using command down"
        }
        _ => return Err("Unknown block".into()),
    };
    call(
        "osascript",
        &["-e", &format!("on run argv\n{script}\nend run"), "--", v],
    )
}
#[test]
fn bounds() {
    assert!(validate("wait", "60001").is_err());
    assert!(validate("url", "file:///tmp").is_err());
    assert!(run(&["run".into(), "wait 1".into()]).is_ok())
}
