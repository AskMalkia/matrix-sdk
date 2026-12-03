# matrix-sdk
> The SDK for the Malkia AI assistant
> [X @MalkiaAssistant](https://x.com/malkiaassistant)

**ALPHA WASI EXTENSION TOOL CALLING VIDEO DEMO**
![Video Demo](./Screencast.gif)

## This is the SDK docs for developing WASM extensions for the Malkia Assistant
The WIT files for WASI (WebAssembly System Interface) module are described in the [wit](./wit) directory. They describe the guest and host functions for the VM that an extension can be called into or call into (`world`). 

```wit
package matrix-units:harness@0.1.1;

// WIT treats all .wit files in a directory as one package

world harness {
    import host; // guest CALLS these; the host implements them

    export guest; // guest IMPLEMENTS these; the host calls them
}

interface host {
    print: func(message: string);

    log: func(level: u8, message: string);

    get-wallet: func() -> list<u8>;
}

interface guest {
    get-extension-name: func() -> string;
    get-extension-display-name: func() -> string;
    get-extension-description: func() -> string;
}
```

Currently the `guest` interface implements the capabilities that are loaded as tool calls into the LLM toolbox:

- Get the name of the extension
- Get the extension display name
- Get th extension's description

### Example program

View the examples folder for a basic extension you can download, compile and host to load as a plugin in the UI. Download the latest APK in the releases folder. The example wasm file in the demo is also in the releases.

Running the program is simple after you install Rust programming language toolchain

```sh
# Install the wasm32-wasip2 target
rustup target add wasm32-wasip2

# Switch into your directory and run
cargo build --target wasm32-wasip2 --release
```

The generated `.wasm` binary is at `./target/wasm32-wasip2/release/basic_extension` which you can host on a server (even localhost) as long as the server is reachable by the device running the app

## LICENSE

These examples are licensed under Apache-2.0 or MIT
