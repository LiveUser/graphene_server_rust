use core::error;
use std::collections::HashMap;
use tokio::net::TcpListener;
use axum::{Router, body::Bytes, extract::State, routing::{post}};
use easy_bson::{Map,Dynamic};
use std::sync::Arc;

pub struct GrapheneServerError{
    pub message:String,
}
pub type Resolver = Arc<dyn Fn(Map,Map) -> Result<Dynamic, GrapheneServerError> + Send + Sync>;
#[derive(Clone)]
pub struct GrapheneQuery{
    pub resolver:HashMap<String,Resolver>,
}
#[derive(Clone)]
pub struct GrapheneMutation{
    pub resolver:HashMap<String,Resolver>,
}
#[derive(Clone)]
struct AppState {
    query: GrapheneQuery,
    mutation: GrapheneMutation,
    variables: Map,
}

async fn handle_post(State(state): State<AppState>, request_body:Bytes) -> Vec<u8>{
    // Convert to Vec<u8> if needed
    let body_bytes: Vec<u8> = request_body.to_vec();

    match Map::load_from_bytes(body_bytes) {
        Err(_)=>{
            let mut error_map:Map = Map::new();
            error_map.insert("error".to_string(), Dynamic::String("Request body must be in BSON format.".to_string()));
            return error_map.save_as_bytes().unwrap_or_default();
        },
        Ok(mut request_body)=>{
            let query_function:Dynamic = request_body.get("query".to_string());
            let mutation_function:Dynamic = request_body.get("mutation".to_string());
            //Check if looking for a query or mutation function
            match query_function {
                Dynamic::String(function_name)=>{
                    //Verify the validity of the function name
                    if state.query.resolver.contains_key(&function_name){
                        //Verify that arguments were passed
                        match request_body.get("variables".to_string()) {
                            Dynamic::Map(arguments)=>{
                                match state.query.resolver[&function_name](arguments, state.variables) {
                                    Err(error) => {
                                        let mut error_map:Map = Map::new();
                                        error_map.insert("error".to_string(), Dynamic::String(error.message));
                                        return error_map.save_as_bytes().unwrap_or_default();
                                    }
                                    Ok(result)=>{
                                        let mut success_map:Map = Map::new();
                                        success_map.insert("data".to_string(), result);
                                        return success_map.save_as_bytes().unwrap_or_default();
                                    }
                                }
                            }
                            _=>{
                                let mut error_map:Map = Map::new();
                                error_map.insert("error".to_string(), Dynamic::String("No variables were passed.".to_string()));
                                return error_map.save_as_bytes().unwrap_or_default();
                            }
                        }
                    }else{
                        let mut error_map:Map = Map::new();
                        error_map.insert("error".to_string(), Dynamic::String("Invalid function name.".to_string()));
                        return error_map.save_as_bytes().unwrap_or_default();
                    }
                }
                Dynamic::Null=>{
                    //TODO: Check if it is a mutation instead
                    match mutation_function {
                        Dynamic::String(function_name)=>{
                            //Verify the validity of the function name
                            match request_body.get("variables".to_string()) {
                                Dynamic::Map(arguments)=>{
                                    match state.mutation.resolver[&function_name](arguments, state.variables) {
                                        Err(error) => {
                                            let mut error_map:Map = Map::new();
                                            error_map.insert("error".to_string(), Dynamic::String(error.message));
                                            return error_map.save_as_bytes().unwrap_or_default();
                                        }
                                        Ok(result)=>{
                                            let mut success_map:Map = Map::new();
                                            success_map.insert("data".to_string(), result);
                                            return success_map.save_as_bytes().unwrap_or_default();
                                        }
                                    }
                                }
                                _=>{
                                    let mut error_map:Map = Map::new();
                                    error_map.insert("error".to_string(), Dynamic::String("No variables were passed.".to_string()));
                                    return error_map.save_as_bytes().unwrap_or_default();
                                }
                            }
                        }
                        Dynamic::Null=>{
                            let mut error_map:Map = Map::new();
                            error_map.insert("error".to_string(), Dynamic::String("Invalid/missing parameters".to_string()));
                            return error_map.save_as_bytes().unwrap_or_default();
                        }
                        _=>{
                            let mut error_map:Map = Map::new();
                            error_map.insert("error".to_string(), Dynamic::String("Invalid/missing parameters".to_string()));
                            return error_map.save_as_bytes().unwrap_or_default();
                        }
                    }
                }
                _=>{
                    let mut error_map:Map = Map::new();
                    error_map.insert("error".to_string(), Dynamic::String("Invalid/missing parameters".to_string()));
                    return error_map.save_as_bytes().unwrap_or_default();
                }
            }
        }
    }
}

pub async fn start_server(port:u16, query_resolver:GrapheneQuery, mutation_resolver:GrapheneMutation, variables:Map) -> () {
    let state = AppState {
        query: query_resolver,
        mutation: mutation_resolver,
        variables: variables,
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
        let mut queries_resolver:HashMap<String,Resolver> = HashMap::new();
        let mut mutations_resolver:HashMap<String,Resolver> = HashMap::new();
        fn respond_to_query(arguments:Map, variables: Map) -> Result<Dynamic, GrapheneServerError>{
            return Ok(Dynamic::String("Hello World".to_string()));
        }
        queries_resolver.insert("greet".to_string(), Arc::new(respond_to_query) as Resolver);
        start_server(
            8080,
            GrapheneQuery { 
                resolver: queries_resolver,
            },
            GrapheneMutation{
                resolver: mutations_resolver,
            },
            Map::new(),
        ).await
    }
}