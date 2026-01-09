use salvo::{oapi::extract::*, prelude::*};
use serde::Serialize;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();

    let acceptor = TcpListener::new("127.0.0.1:8698").bind().await;

    let router = Router::new()
        .get(root)
        .push(Router::with_path("/hello/{name}").get(say_hello))
        .push(Router::with_path("/book/{id:num(1..=100)}").get(get_book));

    let doc = OpenApi::new("test api", env!("CARGO_PKG_VERSION")).merge_router(&router);

    let router = router
        .unshift(doc.into_router("/api-doc/openapi.json"))
        .unshift(SwaggerUi::new("/api-doc/openapi.json").into_router("/swagger-ui"));

    Server::new(acceptor).serve(router).await;
}

#[endpoint]
async fn root() -> &'static str {
    "Hello World"
}

#[endpoint]
async fn say_hello(name: PathParam<String>) -> String {
    format!("Hello, {}!", name)
}

#[endpoint]
async fn get_book(id: PathParam<i32>) -> Json<Book> {
    Json(Book {
        id: *id,
        title: format!("Book {}", id),
    })
}

#[derive(Debug, Clone, Serialize, ToSchema)]
struct Book {
    id: i32,
    title: String,
}
