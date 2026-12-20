use std::{fs,path::{Path,PathBuf},process::Command};
use tiny_http::{Header,Method,Response,Server};
fn pick_player() -> Option<String> {
    let out = Command::new("playerctl").arg("-l").output().ok()?;
    if !out.status.success() { return None; }
    let players: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines().map(str::trim).filter(|s| !s.is_empty()).map(Into::into).collect();
    if players.iter().any(|s| s == "spotify") { return Some("spotify".into()); }
    players.into_iter().find(|s| !s.starts_with("kdeconnect"))
}

fn p(a: &[&str]) -> String {
    let pl = pick_player();
    let mut args: Vec<&str> = Vec::new();
    if let Some(ref name) = pl { args.extend(["-p", name.as_str()]); }
    args.extend_from_slice(a);
    Command::new("playerctl").args(&args).output().ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().into())
        .unwrap_or_default()
}
fn cov(u:&str,dir:&Path)->String{if u.is_empty(){return String::new();}if u.starts_with("file://"){return u.into();}if!u.starts_with("http"){return String::new();}let mut h:u64=0xcbf29ce484222325;for b in u.bytes(){h^=b as u64;h=h.wrapping_mul(0x100000001b3);}let n=format!("{h:x}.jpg");let d=dir.join(&n);if!d.exists(){let _=Command::new("curl").args(["-fsSL","--max-time","5",u,"-o",&d.to_string_lossy()]).status();}if d.exists(){format!("/cover/{n}")}else{String::new()}}
fn state(dir:&Path)->String{let st=p(&["status"]);let st=if st.is_empty(){"Stopped"}else{&st};let t=p(&["metadata","title"]);let ar=p(&["metadata","artist"]);let u=p(&["metadata","mpris:artUrl"]);let pos:f64=p(&["position"]).parse().unwrap_or(0.0);let len:f64=p(&["metadata","mpris:length"]).parse::<f64>().unwrap_or(0.0)/1e6;serde_json::json!({"status":st,"title":if t.is_empty(){"Nothing playing"}else{&t},"artist":ar,"position":pos,"length":len,"cover":cov(&u,dir)}).to_string()}
fn main(){let h=std::env::var("HOME").unwrap_or_else(|_|".".into());let html=PathBuf::from(&h).join("projects/nowplaying/overlay.html");let cache=PathBuf::from(&h).join(".cache/nowplaying-covers");let _=fs::create_dir_all(&cache);let srv=Server::http("127.0.0.1:8765").unwrap();for mut r in srv.incoming_requests(){let u=r.url().split("?").next().unwrap_or("/").to_string();if*r.method()==Method::Post{let c=match u.as_str(){"/cmd/prev"=>Some("previous"),"/cmd/toggle"=>Some("play-pause"),"/cmd/next"=>Some("next"),_=>None};if let Some(c)=c{let _=p(&[c]);let _=r.respond(Response::empty(204));}else{let _=r.respond(Response::empty(404));}continue;}if u=="/state"{let mut resp=Response::from_string(state(&cache));resp.add_header(Header::from_bytes("Content-Type","application/json; charset=utf-8").unwrap());resp.add_header(Header::from_bytes("Cache-Control","no-store").unwrap());let _=r.respond(resp);}else if let Some(n)=u.strip_prefix("/cover/"){let s=Path::new(n).file_name().unwrap_or_default();if let Ok(b)=fs::read(cache.join(s)){let mut resp=Response::from_data(b);resp.add_header(Header::from_bytes("Content-Type","image/jpeg").unwrap());let _=r.respond(resp);}else{let _=r.respond(Response::empty(404));}}else if let Ok(b)=fs::read(&html){let mut resp=Response::from_data(b);resp.add_header(Header::from_bytes("Content-Type","text/html; charset=utf-8").unwrap());let _=r.respond(resp);}else{let _=r.respond(Response::from_string("overlay.html not found").with_status_code(404));}}}
