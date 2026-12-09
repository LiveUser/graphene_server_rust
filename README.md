# Graphene Server
Single endpoint BSON API server. Hecho en 🇵🇷 por Radamés J. Valentín Reyes
## Note:
This is a Rust rewrite of Dart's [graphene_server](https://pub.dev/packages/graphene_server)
## Imports required
~~~rs
use easy_bson::{Map,Dynamic};
use graphene_server_rust::{*};
~~~
## Request URL
Always send the requests to your ip:port/graphene
~~~
http://localhost:5432/graphene
~~~
## HTTP POST Request body
In BSON format
### Query
~~~
{
  "variables": {
    "variable1": 2,
    "variable2": "Hello World"
  },
  "query": "functionName"
}
~~~
### Mutation
~~~
{
  "variables": {
    "variable1": 2,
    "variable2": "Hello World"
  },
  "mutation": "functionName"
}
~~~
## Usage Example
~~~rs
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
~~~