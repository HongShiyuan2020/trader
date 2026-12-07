use crate::model::entity::{
    entity::Entity, node::Node, plan::Plan, plan_node::PlanNode, script::Script, server::Server,
    ssh_key::SSHKey, usage::Usage, user::User, user_plan::UserPlan,
};

pub async fn init_tables() {
    User::init_table().await.unwrap();
    Server::init_table().await.unwrap();
    Plan::init_table().await.unwrap();
    Node::init_table().await.unwrap();
    Usage::init_table().await.unwrap();
    UserPlan::init_table().await.unwrap();
    PlanNode::init_table().await.unwrap();
    SSHKey::init_table().await.unwrap();
    Script::init_table().await.unwrap();
}
