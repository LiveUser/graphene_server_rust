use std::collections::HashMap;
use tokio::net::TcpListener;
use axum::{Router, body::Bytes, extract::State, routing::{post}};
use easy_bson::{Map,Dynamic};
use std::sync::Arc;

pub struct ServerError{
    message:String,
}
pub type Resolver = Arc<dyn Fn() -> Result<Dynamic, ServerError> + Send + Sync>;
#[derive(Clone)]
pub struct GrapheneQuery{
    resolver:HashMap<String,Resolver>,
}
#[derive(Clone)]
pub struct GrapheneMutation{
    resolver:HashMap<String,Resolver>,
}
#[derive(Clone)]
struct AppState {
    query: GrapheneQuery,
    mutation: GrapheneMutation,
}

async fn handle_post(State(state): State<AppState>, request_body:Bytes) -> Vec<u8>{
    // Convert to Vec<u8> if needed
    let body_bytes: Vec<u8> = request_body.to_vec();

    match Map::load_from_bytes(body_bytes) {
        Err(_)=>{
            let error_map:Map = Map::new();
            error_map.insert("error".to_string(), Dynamic::String("Request body must be in BSON format.".to_string()));
            return error_map.save_as_bytes().unwrap_or_default();
        },
        Ok(request_body)=>{
            let query_function:Dynamic = request_body.get("query".to_string());
            let mutation_function:Dynamic = request_body.get("mutation".to_string());
            //Check if looking for a query or mutation function
            match query_function {
                Dynamic::String(function_name)=>{
                    //Verify the validity of the function name
                    
                }
                Dynamic::Null=>{
                    //TODO: Check if it is a mutation instead
                    match mutation_function {
                        Dynamic::String(function_name)=>{
                            //Verify the validity of the function name

                        }
                        Dynamic::Null=>{
                            let error_map:Map = Map::new();
                            error_map.insert("error".to_string(), Dynamic::String("Invalid/missing parameters".to_string()));
                            return error_map.save_as_bytes().unwrap_or_default();
                        }
                        _=>{
                            let error_map:Map = Map::new();
                            error_map.insert("error".to_string(), Dynamic::String("Invalid/missing parameters".to_string()));
                            return error_map.save_as_bytes().unwrap_or_default();
                        }
                    }
                }
                _=>{
                    let error_map:Map = Map::new();
                    error_map.insert("error".to_string(), Dynamic::String("Invalid/missing parameters".to_string()));
                    return error_map.save_as_bytes().unwrap_or_default();
                }
            }
        }
    }
}

pub async fn start_server(port:u16, query_resolver:GrapheneQuery, mutation_resolver:GrapheneMutation) -> () {
    let state = AppState {
        query: query_resolver,
        mutation: mutation_resolver,
    };

    let app:Router = Router::new()
    .route("/graphene", post(handle_post).with_state(state));

    let listener:TcpListener = TcpListener::bind(format!("{}:{}","0.0.0.0",port.to_string())).await.unwrap();
    axum::serve(listener, app).await.unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn it_works() {
        let queries_resolver:HashMap<String,Resolver> = HashMap::new();
        let mutations_resolver:HashMap<String,Resolver> = HashMap::new();

        start_server(
            8080,
            GrapheneQuery { 
                resolver: queries_resolver,
            },
            GrapheneMutation{
                resolver: mutations_resolver,
            }
        ).await
    }
}