use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanCreateQuery {
    pub name: String,
    pub total: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanCreateRes {
    pub id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanPageQuery {
    pub page: i64,
    pub size: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanPageRes {
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanSubQuery {
    pub uid: Option<String>,
    pub pid: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanSubRes {}

#[derive(Debug, Serialize, Deserialize)]
pub struct ClientConfigGet {}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanUsageQuery {}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanUsageRes {}
