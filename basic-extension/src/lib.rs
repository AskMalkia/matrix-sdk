// Run this code using
// rustup target add wasm32-wasip2
// cargo build --target wasm32-wasip2 --release
// Check the file in the ./target/wasm32-wasip2/release/basic_extension and host it on a 
// server the device that the mobile app is installed on
wit_bindgen::generate!({
    path: "../../wit/",
    world: "harness",
});

struct MyExtension;

impl exports::matrix_units::harness::guest::Guest for MyExtension {
    fn get_extension_name() -> String {
        "com.example.basics@v40".to_string()
    }

    fn get_extension_display_name() -> String {
        "Basic Extension".to_string()
    }

    fn get_extension_description() -> String {
        "Solana lamports Echo and Memo".to_string()
    }
}

export!(MyExtension);
