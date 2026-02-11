use anyhow::Result;
use tun::Configuration;

pub fn create_tun(ip: &str) -> Result<tun::Device> {
    let mut config = Configuration::default();

    config
        .address(ip.parse::<std::net::Ipv4Addr>()?)
        .netmask((255, 255, 255, 0))
        .mtu(1500)
        .up();

    #[cfg(target_os = "linux")]
    config.name("tun0");

    let dev = tun::create(&config)?;
    println!("[+] TUN device created");
    println!("[+] TUN IP: {}", ip);

    Ok(dev)
}
