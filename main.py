from fastapi import FastAPI, Path
from pydantic import BaseModel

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
async def get_book(id: int = Path(..., gt=0, lt=101)):
    return Book(id=id, title=f"Book {id}")


@app.get("/news/list")
async def get_news_list(skip: int = 0, limit: int = Path(10, gt=0, lt=101)):
    return {"skip": skip, "limit": limit}
