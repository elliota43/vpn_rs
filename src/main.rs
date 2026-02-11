mod net;
mod tun_device;

use anyhow::Result;
use clap::Parser;
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::os::fd::AsRawFd;

const MTU: usize = 1500;
const PORT: u16 = 51820;
const HELLO: &[u8] = b"HELLO";

#[derive(Parser)]
#[command(name = "vpn")]
struct Args {
    /// Run as a server
    #[arg(short, long)]
    server: bool,

    /// Server IP to connect to (client mode)
    #[arg(short, long)]
    connect: Option<String>,

    /// TUN interface IP address
    #[arg(short, long)]
    tun_ip: String,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if !args.server && args.connect.is_none() {
        anyhow::bail!("Client mode requires --connect <server_ip>");
    }

    // Create TUN device
    let mut tun = tun_device::create_tun(&args.tun_ip)?;
    let tun_fd = tun.as_raw_fd();

    // Create UDP socket
    let socket = net::udp_bind(PORT)?;
    let udp_fd = socket.as_raw_fd();

    let mut peer: Option<SocketAddr> = None;

    // Client: set peer and send handshake
    if !args.server {
        let server_ip = args.connect.as_ref().unwrap();
        let addr = net::peer_addr(server_ip, PORT)?;
        peer = Some(addr);
        socket.send_to(HELLO, addr)?;
        println!("[+] Peer: {}", addr);
    }

    println!("[+] VPN running. Ctrl+C to stop.");

    let mut buf = [0u8; MTU];
    let nfds = std::cmp::max(tun_fd, udp_fd) + 1;

    loop {
        // set up poll
        let mut read_fds = FdSet::new();
        read_fds.set(tun_fd);
        read_fds.set(udp_fd);

        let ready = unsafe {
            libc::select(
                nfds,
                read_fds.as_mut_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };

        if ready < 0 {
            anyhow::bail!("select() failed");
        }

        // TUN -> UDP
        if read_fds.is_set(tun_fd) {
            let n = tun.read(&mut buf)?;
            if let Some(peer_addr) = peer {
                socket.send_to(&buf[..n], peer_addr)?;
            }
        }

        // UDP -> TUN
        if read_fds.is_set(udp_fd) {
            let (n, from) = socket.recv_from(&mut buf)?;

            // Server: learn peer from first packet
            if args.server && peer.is_none() {
                peer = Some(from);
                println!("[+] Peer connected: {}", from);
            }

            // Skip handshake packets
            if n == HELLO.len() && &buf[..n] == HELLO {
                continue;
            }

            tun.write_all(&buf[..n])?;
        }
    }
}

struct FdSet {
    inner: libc::fd_set,
}

impl FdSet {
    fn new() -> Self {
        unsafe {
            let mut set = std::mem::zeroed::<libc::fd_set>();
            libc::FD_ZERO(&mut set);
            FdSet { inner: set }
        }
    }

    fn set(&mut self, fd: i32) {
        unsafe { libc::FD_SET(fd, &mut self.inner) }
    }

    fn is_set(&self, fd: i32) -> bool {
        unsafe { libc::FD_ISSET(fd, &self.inner as *const _ as *mut _) }
    }

    fn as_mut_ptr(&mut self) -> *mut libc::fd_set {
        &mut self.inner
    }
}
