use std::time::SystemTime;
use chrono::{DateTime, Local};
use nanoid::nanoid;
use serde::{Deserialize, Serialize};
use crate::universal;

#[derive(Serialize,Deserialize, Debug, Default)]
pub(crate) struct HomeDataV1 {
    pub daily_tasks: Vec<DailyV1>,
    pub to_not: Vec<TimeSinceV1>,
    pub tasks: Vec<TasksV1>,
}

#[derive(Serialize,Deserialize, Debug)]
pub(crate) struct DailyV1 {
    pub title: String,
    pub description: String,
    pub last_completed: SystemTime,
    pub identifier: String,
}
#[derive(Serialize,Deserialize, Debug)]
pub(crate) struct TimeSinceV1 {
    pub title: String,
    pub description: String,
    pub last_done: SystemTime,
    pub identifier: String,
}
#[derive(Serialize,Deserialize, Debug, Clone)]
pub(crate) struct TasksV1 {
    pub title: String,
    pub description: String,
    pub children: Vec<TasksV1>,
    pub completed: bool,
    pub category : bool,
    pub identifier: String,
}

pub(crate) fn gen_id_v1(data: &HomeDataV1) -> String {
    let mut id = gen_nanoid_v1();
    
    while (data.tasks.iter().any(|t| t.identifier == id) ||
        data.daily_tasks.iter().any(|t| t.identifier == id) ||
        data.to_not.iter().any(|t| t.identifier == id)) {

        id = gen_nanoid_v1();
    }
    
    id
}

pub(crate) fn gen_nanoid_v1() -> String {
    nanoid!(6,&[
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M',
        'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm',
        'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
    ])
}

impl From<&TimeSinceV1> for universal::TimeSinceUniversal {
    fn from(v: &TimeSinceV1) -> Self {
        universal::TimeSinceUniversal {
            title: v.title.clone(),
            description: v.description.clone(),
            last_completed: v.last_done.clone(),
            identifier: v.identifier.clone(),
        }
    }
}
impl From<&DailyV1> for universal::DailyUniversal {
    fn from(value: &DailyV1) -> Self {
        Self {
            title: value.title.clone(),
            description: value.description.clone(),
            last_completed: value.last_completed.clone(),
            identifier: value.identifier.clone(),
        }
    }
}
impl From<&TasksV1> for universal::TasksUniversal {
    fn from(value: &TasksV1) -> Self {
        Self {
            title: value.title.clone(),
            description: value.description.clone(),
            completed: value.completed.clone(),
            children: value.children.iter().map(|v| v.into()).collect(),
            category: value.category.clone(),
            identifier: value.identifier.clone(),
        }
    }
}
impl From<&universal::TasksUniversal> for TasksV1 {
    fn from(v: &universal::TasksUniversal) -> Self {
        Self {
            title: v.title.clone(),
            description: v.description.clone(),
            children: v.children.iter().map(TasksV1::from).collect(),
            category: v.category.clone(),
            completed: v.completed.clone(),
            identifier: v.identifier.clone(),
        }
    }
}
impl From<&universal::TimeSinceUniversal> for TimeSinceV1 {
    fn from(v: &universal::TimeSinceUniversal) -> Self {
        Self {
            title: v.title.clone().clone(),
            description: v.description.clone(),
            identifier: v.identifier.clone(),
            last_done: v.last_completed.clone(),
        }
    }
}
impl From<&universal::DailyUniversal> for DailyV1 {
    fn from(v: &universal::DailyUniversal) -> Self {
        Self {
            title: v.title.clone(),
            description: v.description.clone(),
            last_completed: v.last_completed.clone(),
            identifier: v.identifier.clone(),
        }
    }
}