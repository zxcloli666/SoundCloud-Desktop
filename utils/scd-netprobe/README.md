# scd-netprobe

Desktop implementations of Core's OS network probe (`sc_netcheck::probe::NetProbe`) and system proxy (`sc_net::SystemProxy`) ports, plus localized OS DNS not-found error strings (`dns_not_found_texts()`). Does not register on `sc_app::Builder`, own slices/RPCs/store docs, or run background loops.

## Wire it

- Needs: `sc-net`, `sc-netcheck`.
- Ports implemented:
  - `sc_net::SystemProxy` (`crates/sc-net/src/system_proxy.rs` in Core) on `OsSystemProxy`.
  - `sc_netcheck::probe::NetProbe` (`crates/sc-netcheck/src/probe.rs` in Core) on `OsNetProbe`.
- Module order: no `register` call; pass `Arc::new(OsSystemProxy::new())` and `dns_not_found_texts()` into `sc_net::NetConfig`, and `Arc::new(OsNetProbe::new())` into `sc_netcheck::NetCheckConfig`.

```rust
use std::sync::Arc;

net_config.system_proxy = Some(Arc::new(scd_netprobe::OsSystemProxy::new()));
net_config.dns_not_found_texts = scd_netprobe::dns_not_found_texts();
netcheck_config.probe = Some(Arc::new(scd_netprobe::OsNetProbe::new()));
```

## Owns

- Pure port implementations (`OsNetProbe`, `OsSystemProxy`) and `dns_not_found_texts()`.
- No slices, families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

No persistent tasks or timers. `OsSystemProxy` refreshes its cached proxy snapshot lazily at most every 3 s (`REREAD`); `OsNetProbe::detect_env` runs OS inspection on `spawn_blocking` (Windows `netsh.exe` capped at 3 s).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- Windows: HKCU `Internet Settings` proxy registry, `WSAIoctl(SIO_TCP_INFO)`, ToolHelp32 process scan, WinDivert/zapret/GoodbyeDPI service registry and SCM `QueryServiceStatus` checks, `GetAdaptersAddresses` DNS, and `netsh.exe` TCP timestamps.
- Linux: `hyper_util` system proxy, `getsockopt(TCP_INFO)`, `/proc` scan, zapret configs, systemd units, `/proc/sys/net/ipv4/tcp_timestamps`, `/etc/resolv.conf`, and Unix `gai_strerror`.
- macOS: `hyper_util` system proxy, `proc_listallpids`/`proc_pidpath`, `/etc/resolv.conf`, and Unix `gai_strerror` (`tcp_stats` returns `None`).
- All desktop OSes: `if_addrs` VPN interface detection.

## Test

```sh
cargo test -p scd-netprobe
```
