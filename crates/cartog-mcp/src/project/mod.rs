//! The `project` argument: answer a read tool from another indexed project.

mod path;
mod resolve;
mod schema;
mod target;

pub(crate) use resolve::resolve_project;
pub(crate) use schema::apply_to_router;
pub(crate) use target::{lock_db, Target, ToolScope};

/// Advertised description of the `project` argument on every read tool.
pub(crate) const PROJECT_ARG: &str = "Query another indexed project instead of the current one: \
    an absolute or `~` path to any file or folder inside it, a path relative to the launch folder, \
    its name, or a `db_path`/`id` from cartog_list_projects. Omit for the current project.";
