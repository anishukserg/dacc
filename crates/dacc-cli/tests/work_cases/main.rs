//! Группа `work_cases`: работы и их ритуал — `work new|next|done|land`, срезы, происхождение, независимость, ослабления.

#[path = "../common/mod.rs"]
mod common;
#[path = "../done_support/mod.rs"]
mod done_support;
#[path = "../grant_support/mod.rs"]
mod grant_support;
#[path = "../independence_support/mod.rs"]
mod independence_support;
#[path = "../limitation_support/mod.rs"]
mod limitation_support;
#[path = "../recheck_support/mod.rs"]
mod recheck_support;
#[path = "../work_support/mod.rs"]
mod work_support;

mod admission_handout;
mod admission_landing;
mod changelog_review_binding;
mod defect_origin;
mod executor_autodetect;
mod floor_review_binding;
mod grant_landed_by_boundary;
mod intake_ttl;
mod land_commit;
mod land_independence_contract;
mod land_independence_crate;
mod land_independence_done;
mod land_independence_irreversible;
mod land_independence_persistent;
mod land_independence_refusals;
mod landing_executor;
mod level_conformance;
mod level_requirements;
mod limitation_accepted;
mod limitation_unreadable;
mod message_range;
mod red_before;
mod red_before_history;
mod red_exact_target;
mod request_origin;
mod slice_autoclose;
mod slice_commands;
mod subject_axis;
mod trial_work_new;
mod work_claims;
mod work_commands;
mod work_done;
mod work_done_proofs;
mod work_land_proofs;
mod work_new_facade;
mod work_new_taxonomy;
mod work_next;
mod worktree;
