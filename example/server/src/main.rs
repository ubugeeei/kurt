use actix_web::{get, App, HttpServer, Responder};

#[get("/")]
async fn index() -> impl Responder {
    let html = std::fs::read_to_string("static/index.html").unwrap();
    html
}

#[get("/scroll")]
async fn scroll() -> impl Responder {
    let html = std::fs::read_to_string("static/scroll.html").unwrap();
    html
}

#[get("/js")]
async fn js() -> impl Responder {
    let html = std::fs::read_to_string("static/js.html").unwrap();
    html
}

#[get("/rich")]
async fn rich() -> impl Responder {
    let html = std::fs::read_to_string("static/rich.html").unwrap();
    html
}

#[get("/rich.css")]
async fn rich_css() -> impl Responder {
    let css = std::fs::read_to_string("static/rich.css").unwrap();
    css
}

#[actix_web::main] // or #[tokio::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            // .route("/hello", web::get().to(|| async { "Hello World!" }))
            .service(index)
            .service(scroll)
            .service(js)
            .service(rich)
            .service(rich_css)
    })
    .bind(("localhost", 3000))?
    .run()
    .await
}
