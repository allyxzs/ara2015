use ara2015::grafico::grafico;
use ara2015::json;
use ara2015::nucleo::{analyze, demo, to_json, VERSION};
use ara2015::web::serve;
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        match args.get(i + 1).map(|s| s.as_str()) {
            Some("en" | "pt" | "es") => { args.drain(i..i + 2); }
            _ => { eprintln!("invalid --lang"); std::process::exit(2); }
        }
    }
    match args.first().map(|s| s.as_str()) {
        None | Some("-h" | "--help") => println!("usage: ara2015 demo|plan <items.json>|grafico [path]|serve|--version [--lang en|pt|es]"),
        Some("--version") => println!("ara2015 {}", VERSION),
        Some("demo") => println!("{}", to_json(&demo())),
        Some("plan") => {
            let path = match args.get(1) { Some(p) => p, None => { eprintln!("missing file"); std::process::exit(2); } };
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("error: {}", e); std::process::exit(1); });
            match json::parse(&text).and_then(|v| analyze(v.get("items").cloned().as_ref().unwrap_or(&json::Value::Null))) {
                Ok(r) => println!("{}", to_json(&r)),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); }
            }
        }
        Some("grafico") => {
            if let Some(path) = args.get(1) {
                if let Err(e) = std::fs::write(path, grafico()) { eprintln!("error: {}", e); std::process::exit(1); }
            } else { print!("{}", grafico()); }
        }
        Some("serve") => if let Err(e) = serve() { eprintln!("error: {}", e); std::process::exit(1); },
        Some(other) => { eprintln!("unknown command: {}", other); std::process::exit(2); }
    }
}
