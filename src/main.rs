use ara1175::grafico::chart_svg;
use ara1175::json::parse_activities;
use ara1175::nucleo::{analyze, demo_activities, summary_json, Summary};
use ara1175::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1175 — Companheiro de Neurodiversidade (demo, 2026-12-17)",
        "es" => "ARA 1175 — Compañero de Neurodiversidad (demo, 2026-12-17)",
        _ => "ARA 1175 — Neurodiversity Companion (demo, 2026-12-17)",
    };
    println!("{}", title);
    for i in &s.items {
        println!("- {:<18} {:<9} load {:>5.2}  {}", i.name, i.tag, i.value, i.detail);
    }
    println!("balance {}/100 ({}) · {:.0} min total · {:.0} min rest · sensory peak {:.0}/10 · tips: {}",
        s.score, s.level, s.total_minutes, s.rest_minutes, s.peak_sensory, s.tips.join(", "));
    println!("Note: it does not diagnose; it only organizes what you record.");
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11750").expect("bind 127.0.0.1:11750");
    println!("ARA 1175 Neurodiversity Companion at http://127.0.0.1:11750");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok())).unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1175\",\"porta\":11750}");
        } else if first.starts_with("GET /api/demo") {
            let s = analyze(&demo_activities()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_activities(body).and_then(|a| analyze(&a)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1175 1.0.0"),
        "demo" => show(&analyze(&demo_activities()).unwrap(), lang),
        "plan" | "planejar" => {
            let path = args.get(1).expect("usage: ara1175 plan exemplo/dia.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let acts = parse_activities(&raw).expect("parse activities");
            show(&analyze(&acts).expect("analyze"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_activities())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
               std::process::exit(2); }
    }
}
