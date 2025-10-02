use cynic::impl_scalar;
use serde::{Deserialize, Serialize};

#[cynic::schema("startgg")]
pub mod schema {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Id {
    String(String),
    Int(i32),
}
impl_scalar!(Id, schema::ID);

#[derive(cynic::QueryFragment, Serialize, Debug, Default)]
pub struct Tournament {
    pub id: Option<Id>,
    pub name: Option<String>,
    pub events: Option<Vec<Option<Event>>>,
    pub num_attendees: Option<i32>,
}

#[derive(cynic::QueryFragment, Debug)]
pub struct TournamentConnection {
    pub nodes: Option<Vec<Option<Tournament>>>,
}

#[derive(cynic::QueryVariables)]
pub struct TournamentSearchVariables {
    pub per_page: i32,
    pub name: String
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "TournamentSearchVariables")]
pub struct TournamentSearchQuery {
    #[arguments(query: {perPage: $per_page, filter: {name: $name}})]
    pub tournaments: Option<TournamentConnection>,
}

#[derive(cynic::QueryFragment, Debug, Serialize)]
pub struct Image {
    pub url: Option<String>
}

#[derive(cynic::QueryFragment, Debug, Serialize)]
pub struct Player {
    pub gamer_tag: Option<String>,
    pub prefix: Option<String>,
}

#[derive(cynic::QueryFragment, Debug, Serialize)]
pub struct User {
    pub player: Option<Player>,
    #[arguments(type: "profile")]
    pub images: Option<Vec<Option<Image>>>,
    pub gender_pronoun: Option<String>
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query")]
pub struct CurrentUserQuery {
    pub current_user: Option<User>
}

#[derive(cynic::QueryFragment, Debug, Serialize, Default)]
pub struct Phase {
    pub id: Option<Id>,
    pub name: Option<String>,
}

#[derive(cynic::QueryFragment, Debug, Serialize, Default)]
pub struct Event {
    pub id: Option<Id>,
    pub name: Option<String>,
    pub num_entrants: Option<i32>,
    pub phases: Option<Vec<Option<Phase>>>
}

#[derive(cynic::QueryVariables)]
pub struct FullTournamentVariables {
    id: Option<Id>
}

#[derive(cynic::QueryFragment, Debug)]
#[cynic(graphql_type = "Query", variables = "FullTournamentVariables")]
pub struct FullTournamentQuery {
    #[arguments(id: $id)]
    pub tournament: Option<Tournament>
}