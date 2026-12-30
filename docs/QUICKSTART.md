# ThoxMail quick start

You need [Rust](https://rustup.rs) 1.95 or later.

## Look around

```sh
git clone https://github.com/ttracx/ThoxMail
cd ThoxMail
cargo run --release -p thoxmail -- --sample
```

The sample mailbox is invented and nothing is kept.

## Command line

```sh
cargo run --release -p thoxmail-cli -- run --sample --cmd mail.markAllRead --save demo.thoxmail
cargo run --release -p thoxmail-cli -- list demo.thoxmail --query "has:attachment"
cargo run --release -p thoxmail-cli -- commands
```

## Your own mail

Start without `--sample`, then Send / Receive, Add Account. Use an IMAP account with an app
password. Sign in with Microsoft has been tried for reading mail on macOS; sending has not been tested yet. Sign in with
Google is not available until THOX.ai registers its own app.
