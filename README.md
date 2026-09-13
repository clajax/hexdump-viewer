# hexdump-viewer

A small hex dump viewer written in Rust with no dependencies. It prints byte offsets, hexadecimal octets, and an ASCII gutter; non-printable bytes appear as dots.

```sh
cargo run --bin hexd -- file.bin --width 16
```

The offset is zero-based and the default width is 16 bytes. Widths from 1 to 64 are accepted.

Source: https://github.com/clajax/hexdump-viewer
