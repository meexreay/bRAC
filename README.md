# ![logo](misc/logo.gif)

better RAC client

## Features

- gtk4 modern GUI
- RACv1.99.x and RACv2.0 compatible
- WRAC compatible ([docs](docs/wrac.md))
- chat commands (type /help)
- no ip and date visible for anyone (almost)
- coloring usernames by their clients (CRAB, clRAC, Mefidroniy, etc.)
- many command-line options (see --help)
- rich configuration (--config-path to get file path)
- RACS/WRACS compatible (ex: wracs://meex.lol)
- reading messages chunked (less traffic usage)

![screenshot](misc/image.png)

## How to build

### Linux

1. Make sure [Rust](https://www.rust-lang.org/tools/install) is installed

2. Install dependencies: `gtk4-dev gtk4 openssl-dev openssl`

3. Clone repository
```bash
git clone https://github.com/MeexReay/bRAC.git
cd bRAC
```

4. Run with Cargo
```bash
cargo build -r # build release (target/release/bRAC) 
cargo run -r # build and run
```

5. (Optional) Install it!
```bash
make install
```

Read more about that on the [compiling docs](docs/compiling.md).

<!--
NO MAINTAINER

### Nix package

If you have Nix package manager installed, you can use:

```bash
nix build github:meexreay/bRAC # build release (result/bin/bRAC)
nix run github:meexreay/bRAC # build and run
```
-->

## Quirks idk

### Chat commands

commands are any messages that start with a slash `/` \
messages starting with a slash are sent to chat only if the `--disable-commands` option is specified

- `/help` - show help message
- `/register password` - try to register account
- `/login password` - login to account
- `/clear` - clear chat
- `/spam *args` - spam with text
- `/ping` - get server ping (send + read)

### Documentation

- [Compiling](docs/compiling.md)
- [Avatars](docs/avatars.md)
- [User agents](docs/user_agents.md)
- [Using as crate](docs/crate.md)
- [Authenticated mode](docs/auth_mode.md)
- [WRAC protocol (v2.0)](docs/wrac.md)
- [About RAC URL](docs/url.md)
- [FAQ](docs/faq.md)

## License

This project is licensed under GPLv3
