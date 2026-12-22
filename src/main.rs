use aether_data_rust::app;

#[tokio::main]
async fn main() {
    let app = app();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.expect("porta 3001 disponível");
    println!("AEther Data Rust em http://127.0.0.1:3001");
    axum::serve(listener, app).await.expect("servidor HTTP");
}
