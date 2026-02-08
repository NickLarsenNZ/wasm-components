wit_bindgen::generate!({
    world: "my-world",
    path: "../wit", // Points to shared WIT
});

struct MyGuest;

impl Guest for MyGuest {
    fn hello_world() -> String {
        "Greetings from the modern guest!".to_string()
    }
}

export!(MyGuest);
