use salvo::{oapi::extract::*, prelude::*};
use serde::Serialize;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();

    let acceptor = TcpListener::new("127.0.0.1:8698").bind().await;

    let router = Router::new()
        .get(root)
        .push(Router::with_path("/hello/{name}").get(say_hello))
        .push(Router::with_path("/book/{id:num(1..=100)}").get(get_book))
        .push(Router::with_path("/news/list").get(get_news_list));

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

#[endpoint]
async fn get_news_list(
    skip: QueryParam<u32, false>,
    limit: QueryParam<u32, false>,
) -> anyhow::Result<Json<NewsListQuery>> {
    let limit = limit.unwrap_or(10);
    if limit > 100 {
        Err(AppError::from(AppErrorKind::LimitError))?
    } else {
        Ok(Json(NewsListQuery {
            skip: skip.unwrap_or_default(),
            limit,
        }))
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
struct Book {
    id: i32,
    title: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
struct NewsListQuery {
    skip: u32,
    limit: u32,
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum AppErrorKind {
    #[error("Limit Error")]
    LimitError,
}

#[derive(Debug, Clone, thiserror::Error, Serialize)]
pub struct AppError {
    message: String,
    #[serde(skip)]
    kind: AppErrorKind,
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<AppErrorKind> for AppError {
    fn from(kind: AppErrorKind) -> Self {
        Self {
            message: kind.to_string(),
            kind,
        }
    }
}

#[async_trait]
impl Writer for AppError {
    async fn write(mut self, _req: &mut Request, _depot: &mut Depot, res: &mut Response) {
        match self.kind {
            AppErrorKind::LimitError => res.status_code(StatusCode::BAD_REQUEST).render(Json(self)),
            // _ => res.render(StatusError::internal_server_error()),
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;
