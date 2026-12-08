# bendian-cli

A small Rust CLI that converts integer literals between big and little endian hex. It keeps the original byte width and rejects odd-length hex values.

```sh
cargo run -- 0x12345678 --to le
```

The command above prints:

```text
0x78563412
```

Exit code 2 means the input was rejected. The CLI accepts `le`/`little` and `be`/`big` as direction names.
