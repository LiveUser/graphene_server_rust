use std::collections::HashMap;

use tokio::net::TcpListener;
use axum::{Router, body::Bytes, handler::Handler, routing::{get, post}};
use easy_bson::{Map};

struct ServerError{
    message:String,
}
struct GrapheneQuery{
    resolver:HashMap<String,Result<Vec<u8>,ServerError>>
}

async fn handle_post(request_body:Bytes) -> Vec<u8>{
    
}

pub async fn start_server(port:u16) -> () {
    let app:Router = Router::new()
    .route("/graphene", post(handle_post));

    let listener:TcpListener = TcpListener::bind(format!("{}:{}","0.0.0.0",port.to_string())).await.unwrap();
    axum::serve(listener, app).await.unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn it_works() {
        start_server(8080).await
    }
}