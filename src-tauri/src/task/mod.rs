use serde::Serialize;

pub mod get;
pub mod set;

#[derive(Serialize, Debug)]
pub struct Task{
    id:          String,
    completed:   bool,
    name:        String,
    description: String,
    priority:    u8,
    created_at:  String,
    updated_at:  String
}