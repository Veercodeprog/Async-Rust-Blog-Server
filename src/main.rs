use serde::Serialize;
use std::collections::HashMap;
use std::io::{Error, ErrorKind};
use std::str::FromStr;
use warp::{
    Filter, Rejection, Reply, filters::cors::CorsForbidden, http::Method, http::StatusCode,
    reject::Reject,
};
struct Store {
    blogs: HashMap<BlogId, Blog>,
}
impl Store {
    fn new() -> Self {
        Store {
            blogs: HashMap::new(),
        }
    }

    fn add_blog(mut self, blog: Blog) -> Self {
        self.blogs.insert(blog.id.clone(), blog);
        self
    }
}

#[derive(Debug, Serialize)]
struct Blog {
    id: BlogId,
    title: String,
    content: String,
    category: Option<Vec<String>>,
}
#[derive(Debug, Serialize, Eq, Hash)]
struct BlogId(String);

impl Blog {
    fn new(id: BlogId, title: String, content: String, category: Option<Vec<String>>) -> Self {
        Blog {
            id,
            title,
            content,
            category,
        }
    }
}

impl FromStr for BlogId {
    type Err = std::io::Error;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        match id.is_empty() {
            false => Ok(BlogId(id.to_string())),
            true => Err(Error::new(ErrorKind::InvalidInput, "No id provided")),
        }
    }
}
#[derive(Debug)]
struct InvalidId;
impl Reject for InvalidId {}
async fn get_blogs() -> Result<impl warp::Reply, warp::Rejection> {
    let blog = Blog::new(
        BlogId::from_str("1").expect("No id is provided"),
        "First Blog".to_string(),
        "Content of blog".to_string(),
        Some(vec!["learning guide".to_string()]),
    );
    match blog.id.0.parse::<i32>() {
        Err(_) => Err(warp::reject::custom(InvalidId)),
        Ok(_) => Ok(warp::reply::json(&blog)),
    }
    // Ok(warp::reply::json(&blog))
}

async fn return_error(r: Rejection) -> Result<impl Reply, Rejection> {
    println!("{:?}", r);
    if let Some(error) = r.find::<CorsForbidden>() {
        Ok(warp::reply::with_status(
            error.to_string(),
            StatusCode::FORBIDDEN,
        ))
    } else if let Some(InvalidId) = r.find() {
        Ok(warp::reply::with_status(
            "No valid Id presented".to_string(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ))
    } else {
        Ok(warp::reply::with_status(
            "Route not found".to_string(),
            StatusCode::NOT_FOUND,
        ))
    }
}
#[tokio::main]
async fn main() {
    let cors = warp::cors()
        .allow_any_origin()
        .allow_header("content-type")
        .allow_methods(&[Method::PUT, Method::DELETE, Method::GET, Method::POST]);
    // create a path Filter
    let get_items = warp::get()
        .and(warp::path("blogs"))
        .and(warp::path::end())
        .and_then(get_blogs)
        .recover(return_error);

    let routes = get_items.with(cors);
    // let hello = warp::path("hello").map(|| format!("Hello, World!"));
    // start the server and pass the route filter to it
    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;
}
