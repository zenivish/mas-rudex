use crate::security::Store;
use crate::{db::db_error, transfer};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::{ErrorKind, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};

const BAD: &str = "Kode tidak cocok. Buat QR baru dan periksa arah pengiriman.";
const IO: &str = "Koneksi terputus. Periksa Wi-Fi dan izin jaringan lokal, lalu coba lagi.";
const EXPIRED: &str = "Sesi berakhir. Buat kode baru untuk menyambung.";
const WAIT: Duration = Duration::from_secs(120);
const CHUNK: usize = 32768;
const LIMIT: usize = 32 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Addresses,
    Offer { ip: Ipv4Addr, send: bool },
    Wait { session: u64 },
    Join { code: String, send: bool },
    Cancel,
}

struct Offer {
    socket: TcpListener,
    key: [u8; 32],
    send: bool,
    start: Instant,
}

#[derive(Default)]
pub struct Service {
    ticket: AtomicU64,
    pending: Mutex<Option<Offer>>,
}

fn addresses() -> Result<Vec<Ipv4Addr>, String> {
    let mut ips: Vec<_> = local_ip_address::list_afinet_netifas()
        .map_err(|_| IO)?
        .into_iter()
        .filter_map(|(_, ip)| match ip {
            IpAddr::V4(addr) if addr.is_private() => Some(addr),
            _ => None,
        })
        .collect();
    ips.sort_unstable();
    ips.dedup();
    if let Ok(IpAddr::V4(ip)) = local_ip_address::local_ip() {
        ips.sort_by_key(|a| *a != ip);
    }
    Ok(ips)
}

fn parse(code: &str, send: bool) -> Result<(SocketAddr, [u8; 32]), String> {
    let mut parts = code.trim().split('|');
    if parts.next() != Some("MR12") || parts.next() != Some(if send { "R" } else { "S" }) {
        return Err(BAD.into());
    }
    let address: SocketAddr = parts.next().ok_or(BAD)?.parse().map_err(|_| BAD)?;
    if !matches!(address.ip(),IpAddr::V4(ip) if ip.is_private()) || address.port() < 1024 {
        return Err(BAD.into());
    }
    let raw = parts.next().ok_or(BAD)?;
    if raw.len() != 43 || parts.next().is_some() {
        return Err(BAD.into());
    }
    let key = B64
        .decode(raw)
        .map_err(|_| BAD)?
        .try_into()
        .map_err(|_| BAD)?;
    Ok((address, key))
}

impl Service {
    pub fn cancel(&self) -> Result<(), String> {
        self.ticket.fetch_add(1, Ordering::SeqCst);
        self.pending.lock().map_err(|_| IO)?.take();
        Ok(())
    }
    pub fn run(&self, store: &Store, action: Action) -> Result<Value, String> {
        let pending = || self.pending.lock().map_err(|_| IO);
        let (socket, key, initiator, send, ticket) = match action {
            Action::Addresses => return Ok(json!(addresses()?)),
            Action::Cancel => {
                self.cancel()?;
                return Ok(Value::Null);
            }
            Action::Offer { ip, send } => {
                if !addresses()?.contains(&ip) {
                    return Err("Pilih alamat Wi-Fi di perangkat ini.".into());
                }
                let socket = TcpListener::bind((ip, 0)).map_err(|_| IO)?;
                socket.set_nonblocking(true).map_err(|_| IO)?;
                let addr = socket.local_addr().map_err(|_| IO)?;
                let mut key = [0u8; 32];
                getrandom::fill(&mut key).map_err(|_| IO)?;
                let code = format!(
                    "MR12|{}|{}|{}",
                    if send { "S" } else { "R" },
                    addr,
                    B64.encode(key)
                );
                let session = self.ticket.fetch_add(1, Ordering::SeqCst) + 1;
                *pending()? = Some(Offer {
                    socket,
                    key,
                    send,
                    start: Instant::now(),
                });
                return Ok(json!({"code":code,"session":session}));
            }
            Action::Wait { session } => {
                let offer = {
                    let mut slot = pending()?;
                    if self.ticket.load(Ordering::SeqCst) != session {
                        return Err(EXPIRED.into());
                    }
                    slot.take().ok_or(EXPIRED)?
                };
                let stream = loop {
                    if offer.start.elapsed() >= WAIT
                        || session != self.ticket.load(Ordering::SeqCst)
                    {
                        return Err(EXPIRED.into());
                    }
                    match offer.socket.accept() {
                        Ok((s, SocketAddr::V4(addr))) if addr.ip().is_private() => break s,
                        Ok(_) => continue,
                        Err(e) if e.kind() == ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(120))
                        }
                        Err(_) => return Err(IO.into()),
                    }
                };
                (stream, offer.key, false, offer.send, session)
            }
            Action::Join { code, send } => {
                let (address, key) = parse(&code, send)?;
                let ticket = self.ticket.fetch_add(1, Ordering::SeqCst) + 1;
                let stream =
                    TcpStream::connect_timeout(&address, Duration::from_secs(7)).map_err(|_| IO)?;
                (stream, key, true, send, ticket)
            }
        };
        let start = Instant::now();
        let live = || self.ticket.load(Ordering::SeqCst) == ticket && start.elapsed() < WAIT;
        let mut channel = Channel::connect(socket, &key, initiator, send)?;
        if !live() {
            return Err(EXPIRED.into());
        }
        if send {
            let (text, _) = store.run(|db| {
                let tx = db.transaction().map_err(db_error)?;
                let text = transfer::snapshot(&tx)?;
                tx.commit().map_err(db_error)?;
                Ok(text)
            })?;
            channel.send(text.as_bytes(), live)?;
            Ok(Value::Null)
        } else {
            let data = channel.receive(live)?;
            Ok(Value::String(String::from_utf8(data).map_err(|_| IO)?))
        }
    }
}

fn write_frame(sock: &mut TcpStream, bytes: &[u8]) -> Result<(), String> {
    sock.write_all(&(bytes.len() as u16).to_be_bytes())
        .and_then(|_| sock.write_all(bytes))
        .map_err(|_| IO.into())
}

fn read_frame(sock: &mut TcpStream, buf: &mut [u8]) -> Result<usize, String> {
    let mut len = [0; 2];
    sock.read_exact(&mut len).map_err(|_| IO)?;
    let n = u16::from_be_bytes(len) as usize;
    sock.read_exact(buf.get_mut(..n).ok_or(IO)?)
        .map_err(|_| IO)?;
    Ok(n)
}

struct Channel {
    socket: TcpStream,
    noise: snow::TransportState,
    buf: Vec<u8>,
}

impl Channel {
    fn connect(
        mut socket: TcpStream,
        key: &[u8; 32],
        initiator: bool,
        send: bool,
    ) -> Result<Self, String> {
        socket.set_nonblocking(false).map_err(|_| IO)?;
        let timeout = Some(Duration::from_secs(10));
        socket.set_read_timeout(timeout).map_err(|_| IO)?;
        socket.set_write_timeout(timeout).map_err(|_| IO)?;
        let direction = if send == initiator {
            b"rudex12-push"
        } else {
            b"rudex12-pull"
        };
        let builder = snow::Builder::new(
            "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s"
                .parse()
                .map_err(|_| BAD)?,
        )
        .psk(0, key)
        .map_err(|_| BAD)?
        .prologue(direction)
        .map_err(|_| BAD)?;
        let mut state = if initiator {
            builder.build_initiator()
        } else {
            builder.build_responder()
        }
        .map_err(|_| BAD)?;
        let mut msg = [0; 128];
        for write in [initiator, !initiator] {
            if write {
                let n = state.write_message(&[], &mut msg).map_err(|_| BAD)?;
                write_frame(&mut socket, &msg[..n])?;
            } else {
                let n = read_frame(&mut socket, &mut msg)?;
                state.read_message(&msg[..n], &mut []).map_err(|_| BAD)?;
            }
        }
        Ok(Self {
            socket,
            noise: state.into_transport_mode().map_err(|_| BAD)?,
            buf: vec![0; CHUNK + 16],
        })
    }

    fn put(&mut self, data: &[u8]) -> Result<(), String> {
        let n = self
            .noise
            .write_message(data, &mut self.buf)
            .map_err(|_| BAD)?;
        write_frame(&mut self.socket, &self.buf[..n])
    }

    fn get(&mut self, out: &mut [u8]) -> Result<usize, String> {
        let n = read_frame(&mut self.socket, &mut self.buf)?;
        self.noise
            .read_message(&self.buf[..n], out)
            .map_err(|_| BAD.into())
    }

    fn send(&mut self, data: &[u8], live: impl Fn() -> bool) -> Result<(), String> {
        self.put(&(data.len() as u32).to_be_bytes())?;
        for part in data.chunks(CHUNK) {
            if !live() {
                return Err(EXPIRED.into());
            }
            self.put(part)?;
        }
        let mut ack = [0; 2];
        if self.get(&mut ack)? != 2 || &ack != b"OK" {
            return Err(IO.into());
        }
        Ok(())
    }

    fn receive(&mut self, live: impl Fn() -> bool) -> Result<Vec<u8>, String> {
        let mut size = [0; 4];
        if self.get(&mut size)? != 4 {
            return Err(IO.into());
        }
        let len = u32::from_be_bytes(size) as usize;
        if !(1..=LIMIT).contains(&len) {
            return Err(IO.into());
        }
        let mut data = vec![0; len];
        for part in data.chunks_mut(CHUNK) {
            if !live() {
                return Err(EXPIRED.into());
            }
            if self.get(part)? != part.len() {
                return Err(IO.into());
            }
        }
        self.put(b"OK")?;
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_directions_and_multiple_frames() {
        for send in [true, false] {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let addr = listener.local_addr().unwrap();
            let data = "kuliah 📚".repeat(9000);
            std::thread::scope(|scope| {
                let payload = data.as_bytes();
                let run = move |mut c: Channel, out: bool| {
                    if out {
                        c.send(payload, || true).unwrap()
                    } else {
                        assert_eq!(c.receive(|| true).unwrap(), payload)
                    }
                };
                let receiver = scope.spawn(move || {
                    let s = listener.accept().unwrap().0;
                    run(Channel::connect(s, &[1; 32], false, !send).unwrap(), !send)
                });
                run(
                    Channel::connect(TcpStream::connect(addr).unwrap(), &[1; 32], true, send)
                        .unwrap(),
                    send,
                );
                receiver.join().unwrap();
            });
        }
    }

    #[test]
    fn reject_wrong_role_external_address_and_key() {
        let code = format!("MR12|S|192.168.1.2:41000|{}", B64.encode([7; 32]));
        assert!(parse(&code, true).is_err());
        assert!(parse(&code, false).is_ok());
        assert!(parse(&code.replace("192.168.1.2", "203.0.113.1"), false).is_err());
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let peer = std::thread::spawn(move || {
            Channel::connect(listener.accept().unwrap().0, &[2; 32], false, true).is_err()
        });
        assert!(
            Channel::connect(TcpStream::connect(addr).unwrap(), &[1; 32], true, false).is_err()
        );
        assert!(peer.join().unwrap());
    }
}
