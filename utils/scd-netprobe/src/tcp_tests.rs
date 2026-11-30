use super::read;

#[tokio::test]
async fn a_loopback_connection_reports_its_options() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let accept = tokio::spawn(async move { listener.accept().await.map(|(socket, _)| socket) });
    let stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let _server = accept.await.unwrap().unwrap();
    let stats = read(&stream).expect("TCP_INFO on loopback");
    let sysctl = std::fs::read_to_string("/proc/sys/net/ipv4/tcp_timestamps")
        .map(|value| value.trim() != "0")
        .unwrap_or(stats.timestamps);
    assert_eq!(stats.timestamps, sysctl);
    assert_eq!(stats.syn_retrans, None);
}
