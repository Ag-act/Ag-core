use std::time::{Duration, SystemTime};
use crate::v1::gen_id_v1;

#[derive(Clone, Debug, PartialEq)]
pub struct TasksUniversal {
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) identifier: String,
    pub completed: bool,
    pub(crate) children: Vec<TasksUniversal>,
    pub(crate) category: bool,
}
impl TasksUniversal {
    pub fn new(title: String, description: String, category : bool) -> Self {
        Self{
            title, description,category,
            identifier : gen_id_v1(),
            children : Vec::new(),
            completed: false,
        }
    }
    pub fn get_title(&self) -> String {
        self.title.clone()
    }

    pub fn get_description(&self) -> String {
        self.description.clone()
    }

    pub fn get_identifier(&self) -> String {
        self.identifier.clone()
    }

    pub fn is_completed(&self) -> bool {
        self.completed
    }

    pub fn get_children(&self) -> Vec<TasksUniversal> {
        self.children.clone()
    }

    pub fn is_category(&self) -> bool {
        self.category
    }
    pub(crate) fn set_id(&mut self, id: String) {
        self.identifier = id;
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DailyUniversal {
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) identifier: String,
    pub(crate) last_completed: SystemTime,
}
impl DailyUniversal {
    pub fn new(title: String, description: String) -> Self {
        Self {
            title, description,
            identifier : String::new(),
            last_completed: SystemTime::now().checked_sub(Duration::from_hours(48.0 as u64)).unwrap(),
        }
    }
    pub fn get_title(&self) -> String {
        self.title.clone()
    }

    pub fn get_description(&self) -> String {
        self.description.clone()
    }

    pub fn get_identifier(&self) -> String {
        self.identifier.clone()
    }

    pub fn last_completed(&self) -> SystemTime {
        self.last_completed.clone()
    }
    pub(crate) fn set_id(&mut self, id: String) {
        self.identifier = id;
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TimeSinceUniversal {
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) identifier: String,
    pub(crate) last_completed: SystemTime,
}
impl TimeSinceUniversal {
    pub fn new(title: String, description: String, last_completed : SystemTime) -> Self {
        Self {
            title, description, last_completed,
            identifier : gen_id_v1(),
        }
    }
    pub fn get_title(&self) -> String {
        self.title.clone()
    }

    pub fn get_description(&self) -> String {
        self.description.clone()
    }

    pub fn get_identifier(&self) -> String {
        self.identifier.clone()
    }

    pub fn last_completed(&self) -> SystemTime {
        self.last_completed.clone()
    }
    pub(crate) fn set_id(&mut self, id: String) {
        self.identifier = id;
    }
}
