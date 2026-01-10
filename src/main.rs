use axum::{
    Json, Router,
    extract::{
        FromRequest, FromRequestParts, Path, Query, Request,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/", get(root))
        .route("/hello/{name}", get(say_hello))
        .route("/book/{id}", get(get_book))
        .route("/news/list", get(get_news_list))
        .route("/register", post(register));

    let listenser = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    tracing::info!("Listening on {}", listenser.local_addr().unwrap());

    axum::serve(listenser, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello World!"
}

async fn say_hello(Path(name): Path<String>) -> String {
    format!("Hello, {}!", name)
}

async fn get_book(BookIDPath(id): BookIDPath) -> Json<Book> {
    Json(Book {
        id,
        title: format!("Book {}", id),
    })
}

struct BookIDPath(u8);

#[derive(Debug, Clone, Serialize)]
struct Book {
    id: u8,
    title: String,
}

impl<S> FromRequestParts<S> for BookIDPath
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let id: u8 = Path::from_request_parts(parts, state).await?.0;

        if !(1..=100).contains(&id) {
            Err(AppError::InvalidBookID)
        } else {
            Ok(BookIDPath(id))
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct PaginationQuery {
    #[serde(default)]
    page: u32,
    #[serde(default = "default_limit")]
    limit: u8,
}

fn default_limit() -> u8 {
    10
}

impl<S> FromRequestParts<S> for PaginationQuery
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let pagination: PaginationQuery = Query::from_request_parts(parts, state).await?.0;
        if !(1..=100).contains(&pagination.limit) {
            Err(AppError::InvalidLimit)
        } else {
            Ok(pagination)
        }
    }
}

async fn get_news_list(PaginationQuery { page, limit }: PaginationQuery) -> Json<PaginationQuery> {
    Json(PaginationQuery { page, limit })
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct User {
    username: String,
    password: String,
    email: String,
}

impl<S> FromRequest<S> for User
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let user: User = Json::from_request(req, state).await?.0;
        if !validate_username(&user.username) {
            return Err(AppError::InvalidUsername);
        }
        if !validate_password(&user.password) {
            return Err(AppError::InvalidPassword);
        }
        if !validate_email(&user.email) {
            return Err(AppError::InvalidEmail);
        }
        Ok(user)
    }
}

fn validate_username(username: &str) -> bool {
    username.chars().all(|c| c.is_alphanumeric()) && username.len() >= 3 && username.len() <= 20
}

fn validate_password(password: &str) -> bool {
    password.chars().all(|c| c.is_alphanumeric()) && password.len() >= 8 && password.len() <= 20
}

fn validate_email(email: &str) -> bool {
    email.contains('@') && email.contains('.')
}

async fn register(user: User) -> Json<User> {
    Json(user)
}

#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("Book ID must be between 1 and 100")]
    InvalidBookID,
    #[error("Limit must be less than 100")]
    InvalidLimit,
    #[error("Username must be between 3 and 20 characters")]
    InvalidUsername,
    #[error("Password must be between 8 and 20 characters")]
    InvalidPassword,
    #[error("Email must be a valid email address")]
    InvalidEmail,
    #[error(transparent)]
    PathRejectionError(#[from] PathRejection),
    #[error(transparent)]
    QueryRejectionError(#[from] QueryRejection),
    #[error(transparent)]
    JsonRejectionError(#[from] JsonRejection),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::InvalidBookID
            | Self::InvalidUsername
            | Self::InvalidPassword
            | Self::InvalidEmail
            | Self::InvalidLimit => (StatusCode::BAD_REQUEST, self.to_string()).into_response(),

            Self::PathRejectionError(e) => e.into_response(),
            Self::QueryRejectionError(e) => e.into_response(),
            Self::JsonRejectionError(e) => e.into_response(),
        }
    }
}
