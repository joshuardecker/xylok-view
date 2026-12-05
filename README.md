![](https://github.com/joshuardecker/xylok-view/blob/master/showcase.gif?raw=true)

# Xylok View

Xylok View is a native desktop app that supports Windows, macOS, and Linux. It aims to be a minor upgrade over the official DISA STIG viewer, adding some nice features, better OS compatibility, better performance, and more intuitive sorting options for finding a specific STIG or group of them.

This is primarily developed for [Xylok](https://xylok.io/) employees and customers, but can still be used by anyone looking for the benefits this software provides over the official DISA STIG viewer.

## Build & Run

Building from source should be pretty easy, just make sure to have the latest version of [Rust](https://rustup.rs/) installed on the build system. To run the program, go into the root of this repo and run:

```bash
cargo run --release
```

To build and install the software, go to the root of the repo and run:

```bash
cargo install --path crates/xylok-view
```

Then run the xylok-view command anywhere to open the program:

```bash
xylok-view
```

## Contributing

This software is in active development. If you have suggestions or find a bug, feel free to open an issue or reach out.
