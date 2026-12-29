//! Klien ringan Hikvision ISAPI (HTTP Digest) untuk snapshot JPEG.
//! Tidak memakai SDK Hikvision (port 8000) dan tidak butuh ffmpeg.

use md5::{Digest, Md5};
use std::collections::HashMap;
use std::io::Read;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn md5_hex(s: &str) -> String {
    let mut h = Md5::new();
    h.update(s.as_bytes());
    let out = h.finalize();
    use std::fmt::Write;
    let mut hex = String::with_capacity(32);
    for b in out.iter() {
        let _ = write!(&mut hex, "{:02x}", b);
    }
    hex
}

fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn escape_quoted(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[derive(Clone, Debug, Default)]
pub struct AuthState {
    realm: String,
    nonce: String,
    opaque: Option<String>,
    qop: Option<String>,
    algorithm: Option<String>,
    nc: u32,
}

/// Parse header `WWW-Authenticate: Digest realm="...", nonce="...", ...`
pub fn parse_challenge(header: &str) -> Option<AuthState> {
    let trimmed = header.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("digest") {
        return None;
    }
    let rest = trimmed[6..].trim_start();

    let mut map: HashMap<String, String> = HashMap::new();
    let bytes = rest.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b',' || bytes[i] == b'\t') {
            i += 1;
        }
        let key_start = i;
        while i < bytes.len() && bytes[i] != b'=' && bytes[i] != b',' {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            break;
        }
        let key = rest[key_start..i].trim().to_ascii_lowercase();
        i += 1; // skip '='
        let val = if i < bytes.len() && bytes[i] == b'"' {
            i += 1;
            let mut v = String::new();
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 1;
                }
                v.push(bytes[i] as char);
                i += 1;
            }
            if i < bytes.len() {
                i += 1; // closing quote
            }
            v
        } else {
            let vs = i;
            while i < bytes.len() && bytes[i] != b',' {
                i += 1;
            }
            rest[vs..i].trim().to_string()
        };
        map.insert(key, val);
    }

    let realm = map.get("realm")?.clone();
    let nonce = map.get("nonce")?.clone();
    Some(AuthState {
        realm,
        nonce,
        opaque: map.get("opaque").cloned(),
        qop: map.get("qop").cloned(),
        algorithm: map.get("algorithm").cloned(),
        nc: 0,
    })
}

#[allow(clippy::too_many_arguments)]
fn digest_response(
    user: &str,
    pass: &str,
    realm: &str,
    nonce: &str,
    nc: &str,
    cnonce: &str,
    qop: Option<&str>,
    method: &str,
    uri: &str,
) -> String {
    let ha1 = md5_hex(&format!("{user}:{realm}:{pass}"));
    let ha2 = md5_hex(&format!("{method}:{uri}"));
    match qop {
        Some(q) => md5_hex(&format!("{ha1}:{nonce}:{nc}:{cnonce}:{q}:{ha2}")),
        None => md5_hex(&format!("{ha1}:{nonce}:{ha2}")),
    }
}

impl AuthState {
    pub fn header(&mut self, user: &str, pass: &str, method: &str, uri: &str) -> String {
        self.nc = self.nc.wrapping_add(1);
        let nc = format!("{:08x}", self.nc);
        let cnonce = md5_hex(&format!(
            "{}:{}:{}:{}",
            self.nonce,
            nc,
            std::process::id(),
            now_nanos()
        ));
        let qop = self
            .qop
            .as_deref()
            .and_then(|q| q.split(',').map(|s| s.trim()).find(|s| *s == "auth"));
        let response = digest_response(
            user, pass, &self.realm, &self.nonce, &nc, &cnonce, qop, method, uri,
        );

        let mut h = format!(
            "Digest username=\"{}\", realm=\"{}\", nonce=\"{}\", uri=\"{}\", response=\"{}\", algorithm={}",
            escape_quoted(user),
            escape_quoted(&self.realm),
            escape_quoted(&self.nonce),
            escape_quoted(uri),
            response,
            self.algorithm.as_deref().unwrap_or("MD5")
        );
        if let Some(o) = &self.opaque {
            h.push_str(&format!(", opaque=\"{}\"", escape_quoted(o)));
        }
        if let Some(q) = qop {
            h.push_str(&format!(", qop={q}, nc={nc}, cnonce=\"{cnonce}\""));
        }
        h
    }
}

pub struct HttpResult {
    pub status: u16,
    pub body: Vec<u8>,
    pub challenge: Option<String>,
}

#[derive(Clone)]
pub struct HikClient {
    agent: ureq::Agent,
    base: String,
    user: String,
    pass: String,
    auth: Option<AuthState>,
}

impl HikClient {
    pub fn new(host: &str, port: u16, user: &str, pass: &str) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(4))
            .timeout(Duration::from_secs(8))
            .build();
        Self {
            agent,
            base: format!("http://{}:{}", host.trim(), port),
            user: user.to_string(),
            pass: pass.to_string(),
            auth: None,
        }
    }

    fn raw_get(&self, path: &str, auth_header: Option<&str>) -> Result<HttpResult, String> {
        let url = format!("{}{}", self.base, path);
        let mut req = self.agent.get(&url);
        if let Some(a) = auth_header {
            req = req.set("Authorization", a);
        }
        let resp = match req.call() {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(e) => return Err(format!("koneksi gagal: {e}")),
        };
        let status = resp.status();
        let challenge = resp.header("WWW-Authenticate").map(|s| s.to_string());
        let mut body = Vec::new();
        resp.into_reader()
            .take(32 * 1024 * 1024)
            .read_to_end(&mut body)
            .map_err(|e| format!("gagal membaca respons: {e}"))?;
        Ok(HttpResult {
            status,
            body,
            challenge,
        })
    }

    /// GET dengan HTTP Digest auth; otomatis meminta challenge dan retry sekali bila nonce kedaluwarsa.
    pub fn get(&mut self, path: &str) -> Result<HttpResult, String> {
        if self.auth.is_none() {
            let r = self.raw_get(path, None)?;
            if r.status != 401 {
                return Ok(r);
            }
            self.auth = r.challenge.as_deref().and_then(parse_challenge);
            if self.auth.is_none() {
                return Err("Perangkat meminta autentikasi tetapi skemanya tidak dikenali (bukan Digest MD5).".into());
            }
        }

        for attempt in 0..2 {
            let header = {
                let auth = self.auth.as_mut().expect("auth state ada");
                auth.header(&self.user, &self.pass, "GET", path)
            };
            let r = self.raw_get(path, Some(&header))?;
            if r.status == 401 {
                if let Some(new_auth) = r.challenge.as_deref().and_then(parse_challenge) {
                    self.auth = Some(new_auth);
                    if attempt == 0 {
                        continue;
                    }
                }
                return Err("Autentikasi gagal (401). Periksa username/password perangkat.".into());
            }
            return Ok(r);
        }
        unreachable!()
    }
}

#[derive(Clone, Debug)]
pub struct Channel {
    /// ID stream utama, mis. 101 = kamera 1 main stream, 201 = kamera 2.
    pub main_id: u32,
    pub name: String,
}

pub struct Discovery {
    pub device_name: Option<String>,
    pub channels: Vec<Channel>,
    pub client: HikClient,
}

pub fn fetch_snapshot(client: &mut HikClient, stream_id: u32) -> Result<Vec<u8>, String> {
    let path = format!("/ISAPI/Streaming/channels/{stream_id}/picture");
    let r = client.get(&path)?;
    if r.status != 200 {
        return Err(format!("HTTP {} saat mengambil gambar", r.status));
    }
    if !(r.body.starts_with(&[0xFF, 0xD8]) || r.body.starts_with(&[0x89, b'P', b'N', b'G'])) {
        return Err("Respons perangkat bukan gambar JPEG".into());
    }
    Ok(r.body)
}

fn xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    let v = xml[s..e].trim();
    if v.is_empty() {
        None
    } else {
        Some(v.to_string())
    }
}

fn xml_blocks<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(s) = rest.find(&open) {
        let after = &rest[s + open.len()..];
        match after.find(&close) {
            Some(e) => {
                out.push(&after[..e]);
                rest = &after[e + close.len()..];
            }
            None => break,
        }
    }
    out
}

fn channels_from_streaming(client: &mut HikClient) -> Vec<Channel> {
    let Ok(r) = client.get("/ISAPI/Streaming/channels") else {
        return Vec::new();
    };
    if r.status != 200 {
        return Vec::new();
    }
    let xml = String::from_utf8_lossy(&r.body);
    let mut out: Vec<Channel> = Vec::new();
    for block in xml_blocks(&xml, "StreamingChannel") {
        let Some(id) = xml_tag(block, "id").and_then(|v| v.parse::<u32>().ok()) else {
            continue;
        };
        if id < 100 || id % 100 != 1 {
            continue; // hanya main stream (101, 201, 301, ...)
        }
        if out.iter().any(|c| c.main_id == id) {
            continue;
        }
        let name = xml_tag(block, "channelName").unwrap_or_else(|| format!("CH {}", id / 100));
        out.push(Channel { main_id: id, name });
    }
    out.sort_by_key(|c| c.main_id);
    out
}

fn channels_from_input_proxy(client: &mut HikClient) -> Vec<Channel> {
    let Ok(r) = client.get("/ISAPI/ContentMgmt/InputProxy/channels") else {
        return Vec::new();
    };
    if r.status != 200 {
        return Vec::new();
    }
    let xml = String::from_utf8_lossy(&r.body);
    let mut out: Vec<Channel> = Vec::new();
    for block in xml_blocks(&xml, "InputProxyChannel") {
        let Some(id) = xml_tag(block, "id").and_then(|v| v.parse::<u32>().ok()) else {
            continue;
        };
        let name = xml_tag(block, "name").unwrap_or_else(|| format!("CH {id}"));
        let main_id = id * 100 + 1;
        if out.iter().any(|c| c.main_id == main_id) {
            continue;
        }
        out.push(Channel { main_id, name });
    }
    out.sort_by_key(|c| c.main_id);
    out
}

fn probe_channels(client: &HikClient) -> Vec<Channel> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        for ch in 1..=32u32 {
            let tx = tx.clone();
            let mut c = client.clone();
            s.spawn(move || {
                if fetch_snapshot(&mut c, ch * 100 + 1).is_ok() {
                    let _ = tx.send(ch);
                }
            });
        }
    });
    drop(tx);
    let mut ids: Vec<u32> = rx.iter().collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .map(|ch| Channel {
            main_id: ch * 100 + 1,
            name: format!("CH {ch}"),
        })
        .collect()
}

pub fn discover(host: &str, port: u16, user: &str, pass: &str) -> Result<Discovery, String> {
    if host.trim().is_empty() {
        return Err("IP/host perangkat belum diisi.".into());
    }
    let mut client = HikClient::new(host, port, user, pass);

    // Uji kredensial + ambil nama perangkat.
    let info = client.get("/ISAPI/System/deviceInfo").map_err(|e| {
        if port == 554 || port == 8000 {
            format!(
                "{e}. Catatan: aplikasi ini memakai port HTTP ISAPI (biasanya 80), bukan 554 (RTSP) atau 8000 (SDK)."
            )
        } else {
            e
        }
    })?;
    if info.status != 200 {
        return Err(format!(
            "Perangkat {}:{} membalas HTTP {} untuk ISAPI (pastikan port HTTP ISAPI benar, umumnya 80).",
            host.trim(),
            port,
            info.status
        ));
    }
    let info_xml = String::from_utf8_lossy(&info.body);
    let device_name = xml_tag(&info_xml, "deviceName");

    let mut channels = channels_from_streaming(&mut client);
    if channels.is_empty() {
        channels = channels_from_input_proxy(&mut client);
    } else {
        // Di banyak NVR, channelName pada /Streaming/channels hanya berupa ID stream
        // (mis. "101"); ambil nama kamera sebenarnya dari daftar channel perangkat.
        let names: HashMap<u32, String> = channels_from_input_proxy(&mut client)
            .into_iter()
            .map(|c| (c.main_id, c.name))
            .collect();
        for c in &mut channels {
            if !c.name.is_empty() && c.name.chars().all(|ch| ch.is_ascii_digit()) {
                if let Some(n) = names.get(&c.main_id) {
                    c.name = n.clone();
                }
            }
        }
    }
    if channels.is_empty() {
        channels = probe_channels(&client);
    }
    if channels.is_empty() {
        return Err("Tidak ada channel kamera yang ditemukan di perangkat ini.".into());
    }

    Ok(Discovery {
        device_name,
        channels,
        client,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn parse_real_hikvision_challenge() {
        let h = r#"Digest realm="6a064ff450728d97bf3b0477", domain="/", qop="auth", nonce="f98966653c4a5f4f:6a064ff450728d97bf3b0477:1a2bd1edf44:1", opaque="799d5", algorithm="MD5", stale="FALSE""#;
        let a = parse_challenge(h).expect("challenge valid");
        assert_eq!(a.realm, "6a064ff450728d97bf3b0477");
        assert_eq!(a.qop.as_deref(), Some("auth"));
        assert_eq!(a.opaque.as_deref(), Some("799d5"));
        assert_eq!(a.algorithm.as_deref(), Some("MD5"));
        assert!(a.nonce.starts_with("f98966653c4a5f4f:"));
    }

    #[test]
    fn rfc2617_digest_vector() {
        let resp = digest_response(
            "Mufasa",
            "Circle Of Life",
            "testrealm@host.com",
            "dcd98b7102dd2f0e8b11d0f600bfb0c093",
            "00000001",
            "0a4f113b",
            Some("auth"),
            "GET",
            "/dir/index.html",
        );
        assert_eq!(resp, "6629fae49393a05397450978507c4ef1");
    }

    #[test]
    fn digest_flow_against_mock_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut saw_auth = false;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                    if line.to_ascii_lowercase().starts_with("authorization:") {
                        saw_auth = true;
                    }
                }
                let mut stream = stream;
                if !saw_auth {
                    let body = b"unauthorized";
                    write!(
                        stream,
                        "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Digest realm=\"test\", nonce=\"abc123\", qop=\"auth\", opaque=\"xyz\", algorithm=MD5\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .unwrap();
                    stream.write_all(body).unwrap();
                } else {
                    let body: [u8; 4] = [0xFF, 0xD8, 0xFF, 0xD9];
                    write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .unwrap();
                    stream.write_all(&body).unwrap();
                }
            }
        });

        let mut c = HikClient::new("127.0.0.1", port, "admin", "pass");
        let r = c.get("/ISAPI/Streaming/channels/101/picture").unwrap();
        assert_eq!(r.status, 200);
        assert_eq!(r.body, vec![0xFF, 0xD8, 0xFF, 0xD9]);
        server.join().unwrap();
    }

    #[test]
    fn parse_channel_xml() {
        let xml = r#"<StreamingChannelList><StreamingChannel><id>101</id><channelName>Gerbang</channelName></StreamingChannel><StreamingChannel><id>102</id><channelName>Gerbang</channelName></StreamingChannel><StreamingChannel><id>201</id><channelName>Parkir</channelName></StreamingChannel></StreamingChannelList>"#;
        let blocks = xml_blocks(xml, "StreamingChannel");
        assert_eq!(blocks.len(), 3);
        assert_eq!(xml_tag(blocks[0], "id").as_deref(), Some("101"));
        assert_eq!(xml_tag(blocks[2], "channelName").as_deref(), Some("Parkir"));
    }
}
