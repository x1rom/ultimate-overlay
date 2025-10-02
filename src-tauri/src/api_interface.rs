use cynic::{GraphQlResponse, QueryBuilder};
use reqwest::{Client, Error};
use serde_json::{json, Value};
use urlencoding::encode;

use crate::queries::{CurrentUserQuery, Id, Tournament, User};

const API_URL: &str = "https://api.start.gg/gql/alpha";

pub async fn api_search_tournaments(name: String) -> Result<Vec<Tournament>, Error> {
    let hits_per_page = 20;
    let encoded_name = encode(&name);

    let url = "https://uyv40osm89-dsn.algolia.net/1/indexes/*/queries?x-algolia-application-id=UYV40OSM89&x-algolia-api-key=MmU4YjZmZWY1MTIxMjA1ZjgyOGVhOGZkMDM4NWYxNmQ0NDdkZDg1NjZhMDJkNTk4ZTU4Y2IxNDA5N2FmMDIxOGZpbHRlcnM9cHVibGlzaGVkJTNBdHJ1ZStBTkQrdGVzdE1vZGUlM0FmYWxzZStBTkQrc2FuZGJveE1vZGUlM0FmYWxzZStBTkQrYXBwcm92ZWQlM0F0cnVlJmF0dHJpYnV0ZXNUb1JldHJpZXZlPSU1QiUyMnByb2ZpbGVUeXBlJTIyJTJDJTIycHJvZmlsZUlkJTIyJTVE";
    let body = json!({
        "requests": [
            {
            "indexName": "omnisearch",
            "params": format!("hitsPerPage={}&query={}", hits_per_page, encoded_name)
            }
        ]
    });

    let response = Client::new().post(url).json(&body).send().await?;
    let response_object: Value = response.json().await.unwrap();

    let mut tournaments: Vec<Tournament> = vec![]; 
    if let Some(hits) = response_object["results"][0]["hits"].as_array() {
        for hit in hits {
            let id = hit.get("profileId").and_then(|v| v.as_i64()).unwrap();
            let mut name = hit["_highlightResult"]["name"].get("value").and_then(|v| v.as_str()).unwrap().to_string();
            name = name.replace("<em>", "");
            name = name.replace("</em>", "");
            tournaments.push(Tournament {
                id: Some(Id::Int(id as i32)),
                name: Some(name),
                ..Default::default()
            });
        }
    }

    Ok(tournaments)
}

pub async fn api_get_current_user(token: String)-> Result<User, Error>{
    let operation = CurrentUserQuery::build({});
    let response = Client::new().post(API_URL).bearer_auth(token).json(&operation).send().await?;
    let response_body: GraphQlResponse<CurrentUserQuery> = response.json().await?;

    Ok(response_body.data.unwrap().current_user.unwrap())
}