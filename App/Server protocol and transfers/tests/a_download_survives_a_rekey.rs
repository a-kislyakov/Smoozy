//! **Two download channels in full flow survive a re-key this end starts, over
//! a line with a round trip on it.** 2026-12-22, the outside code brought up to
//! date. Off by default: it moves 2.3 GB and takes a few minutes.
//!
//! From `russh` 0.65.4 such a re-key ends the connection if more than 4 MiB
//! arrives before the machine answers it. `Download` Q1's ceiling of two
//! channels stays inside that; four were cut. The machine is this system's own
//! `sshd`, held to a cipher it does not re-key itself inside 2 GiB, which is
//! where this end starts one.
//! Nothing outside a temporary folder is written.
#![cfg(unix)]

use std::time::Duration;

use smoozy_server_protocol::transport::ssh::open;
use smoozy_server_protocol::transport::{Credential, DecideHostTrust, Endpoint, Figures, HostTrust};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const THE_CHANNELS: usize = 2;
const MIB_EACH: u64 = 1100;

struct Yes;
impl DecideHostTrust for Yes {
    fn decide(&mut self, _: &[u8]) -> HostTrust {
        HostTrust::Proceed
    }
}

/// The machine's bytes reach the desk 150 ms after it sent them; the desk's go
/// at once.
async fn a_line_with_a_round_trip(machine: tokio::net::TcpStream, desk: tokio::net::TcpStream) {
    let (mut desk_reads, mut desk_writes) = desk.into_split();
    let (mut machine_reads, mut machine_writes) = machine.into_split();
    tokio::spawn(async move {
        let _ = tokio::io::copy(&mut desk_reads, &mut machine_writes).await;
        let _ = machine_writes.shutdown().await;
    });
    let (send, mut take) = tokio::sync::mpsc::unbounded_channel::<(tokio::time::Instant, Vec<u8>)>();
    tokio::spawn(async move {
        let mut held = vec![0u8; 256 * 1024];
        while let Ok(n) = machine_reads.read(&mut held).await {
            let due = tokio::time::Instant::now() + Duration::from_millis(150);
            if n == 0 || send.send((due, held[..n].to_vec())).is_err() {
                break;
            }
        }
    });
    while let Some((due, bytes)) = take.recv().await {
        tokio::time::sleep_until(due).await;
        if desk_writes.write_all(&bytes).await.is_err() {
            break;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "moves 2.3 GB through this system's own sshd in a few minutes; run on purpose"]
async fn two_download_channels_survive_a_rekey_on_a_line_with_a_round_trip() {
    let folder = std::env::temp_dir().join(format!("smzy-rekey-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    for key in ["host", "client"] {
        let made = std::process::Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", key, "-f"])
            .arg(folder.join(key))
            .status()
            .expect("ssh-keygen runs");
        assert!(made.success());
    }
    let config = folder.join("sshd_config");
    std::fs::write(
        &config,
        format!(
            "HostKey {}\nAuthorizedKeysFile {}\nPidFile none\nUsePAM no\nStrictModes no\n\
             PasswordAuthentication no\nKbdInteractiveAuthentication no\n\
             Ciphers aes256-gcm@openssh.com\n\
             Subsystem sftp /bin/dd if=/dev/zero bs=1048576 count={MIB_EACH}\n",
            folder.join("host").display(),
            folder.join("client.pub").display()
        ),
    )
    .expect("the configuration is written");

    let to_sshd = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("a listener");
    let machine = tokio::net::TcpStream::connect(to_sshd.local_addr().expect("an address"))
        .await
        .expect("the pair connects");
    let (sshds, _) = to_sshd.accept().expect("the pair is accepted");
    let sshds_too = sshds.try_clone().expect("the socket twice");
    let mut sshd = std::process::Command::new("/usr/sbin/sshd")
        .args(["-i", "-e", "-f"])
        .arg(&config)
        .stdin(std::process::Stdio::from(std::os::fd::OwnedFd::from(sshds)))
        .stdout(std::process::Stdio::from(std::os::fd::OwnedFd::from(sshds_too)))
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("OpenSSH's own server starts");

    let line = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.expect("a line");
    let port = line.local_addr().expect("an address").port();
    tokio::spawn(async move {
        let (desk, _) = line.accept().await.expect("the desk connects");
        a_line_with_a_round_trip(machine, desk).await;
    });

    let connection = open(
        &Endpoint {
            host: "127.0.0.1".to_string(),
            port,
            username: std::env::var("USER").expect("a user"),
        },
        Credential { private_key_file: folder.join("client"), passphrase: None },
        Figures { interval: Duration::from_secs(15), unanswered_before_the_break: 3 },
        Box::new(Yes),
    )
    .await
    .expect("the connection opens");

    let mut channels = Vec::new();
    for _ in 0..THE_CHANNELS {
        let mut stream = connection.open_a_subsystem_channel().await.expect("a channel");
        channels.push(tokio::spawn(async move {
            let mut got = 0u64;
            let mut held = vec![0u8; 256 * 1024];
            loop {
                match stream.read(&mut held).await {
                    Ok(0) | Err(_) => return got,
                    Ok(n) => got += n as u64,
                }
            }
        }));
    }
    let mut came = Vec::new();
    for channel in channels {
        came.push(channel.await.expect("the reading ends") >> 20);
    }
    let ended = connection.ended();
    connection.tear_down().await;
    let _ = sshd.kill();
    let _ = sshd.wait();
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(came, [MIB_EACH; THE_CHANNELS], "the connection ended: {ended:?}");
}
