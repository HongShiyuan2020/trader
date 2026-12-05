use serde::{Deserialize, Serialize, de};

use crate::model::entity::{node::NodeStatus, plan::Plan};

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
pub struct PlanPageByUserQuery {
    pub uid: i64,
    pub page: i64,
    pub size: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodePageByPlanQuery {
    pub pid: i64,
    pub page: i64,
    pub size: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanPageNode {
    pub id: Option<i64>,
    pub usage: Option<i64>,
    pub name: Option<String>,
    #[serde(alias="type")]
    pub typ: Option<String>,
    pub status: Option<NodeStatus>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanPageElm {
    pub plan_info: Plan,
    pub nodes: Vec<PlanPageNode>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanSubQuery {
    pub uid: Option<i64>,
    pub pid: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanSubRes {
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ClientConfigGet {}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanUsageQuery {}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanUsageRes {}
