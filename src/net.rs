use anyhow::Result;
use std::net::{SocketAddr, UdpSocket};

pub fn udp_bind(port: u16) -> Result<UdpSocket> {
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse()?;
    let socket = UdpSocket::bind(addr)?;
    println!("[+] UDP listening on port {}", port);
    Ok(socket)
}

pub fn peer_addr(host: &str, port: u16) -> Result<SocketAddr> {
    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    Ok(addr)
}
