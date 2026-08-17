use sse_shared::id::uuid::UuidV7;

fn main() {
    println!("Hello, world!");
    let uid = UuidV7::new();
    println!("uid : {:?}", uid)
}
