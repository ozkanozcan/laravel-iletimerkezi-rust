# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.5] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.4] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.3] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.2] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release: İleti Merkezi SMS for Laravel Rust, the counterpart of the PHP package `iletimerkezi/iletimerkezi-laravel`.

### Added

- `IletimerkeziClient`, an async client for the İleti Merkezi JSON API: `send` (one number), `send_to_many` (one text,
  many numbers), `send_bulk` (a different text per number, grouped into one order), `cancel`, `balance` and
  `senders`, with key and hash authentication, timeouts, proxy support and a configurable API base URL.
- Turkish text is sent as UTF-8 JSON; optional scheduled send (`sendDateTime`), `iys` and `iysList` options.
- `PhoneNumber` / `normalize_phone`: `0532...`, `+90532...`, `0090532...`, `90532...` and `532...` all become
  `905XXXXXXXXX`; invalid numbers fail before any request.
- Typed errors: `ApiError` with the documented status codes mapped to English messages and Turkish constants
  (`message_tr()`), and `ChannelError` for configuration and routing problems.
- `laravel` feature (default): `IletimerkeziConfig` section (`ILETIMERKEZI_*` variables),
  `IletimerkeziServiceProvider` (client singleton), the `iletimerkezi` notification channel and the
  `iletimerkezi:test` command.
