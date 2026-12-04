use serde::{Deserialize, Serialize};

use crate::model::entity::plan::Plan;

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeUsage {
    pub id: i64,
    pub usage: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanCreateQuery {
    pub name: String,
    pub total: i64,
    pub nodes: Vec<NodeUsage>,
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
pub struct PlanPageElm {
    pub plan_info: Plan,
    pub nodes: Vec<NodeUsage>,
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
