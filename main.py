from fastapi import FastAPI, Path, Response
from pydantic import BaseModel, Field

app = FastAPI()


class Book(BaseModel):
    id: int
    title: str


@app.get("/")
async def root():
    return {"message": "Hello World"}


@app.get("/hello/{name}")
async def say_hello(name: str):
    return {"message": f"Hello {name}"}


@app.get("/book/{id}")
async def get_book(id: int = Path(..., gt=0, lt=101)) -> Book:
    return Book(id=id, title=f"Book {id}")


@app.get("/news/list")
async def get_news_list(
    skip: int = 0, limit: int = Path(10, gt=0, lt=101)
) -> dict[str, int]:
    return {"skip": skip, "limit": limit}


class User(BaseModel):
    username: str = Field(..., min_length=3, max_length=20)
    password: str = Field(..., min_length=8, max_length=20)
    email: str


@app.post("/register")
async def register(user: User) -> User | Response:
    if not validate_username(user.username):
        return Response(status_code=400, content="Invalid username")
    if not validate_password(user.password):
        return Response(status_code=400, content="Invalid password")
    if not validate_email(user.email):
        return Response(status_code=400, content="Invalid email")
    return user


def validate_username(username: str) -> bool:
    return all(c.isalpha() or c.isdigit() for c in username)


def validate_password(password: str) -> bool:
    return all(c.isalpha() or c.isdigit() for c in password)


def validate_email(email: str) -> bool:
    return "@" in email and "." in email
