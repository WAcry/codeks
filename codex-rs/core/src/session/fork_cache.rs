// codeks 0057: keep logical fork descendants on the original Responses cache route.
use std::collections::HashSet;

use crate::agent::control::LocalAgentRuntime;
use codex_history::InitialHistory;
use codex_history::RolloutItem;
use codex_protocol::SessionId;
use codex_protocol::ThreadId;
use codex_protocol::protocol::SessionMeta;
use codex_thread_store::LoadThreadHistoryParams;
use codex_thread_store::ThreadStore;

pub(super) async fn worker_route(
    session: SessionId,
    runtime: &LocalAgentRuntime,
    store: &dyn ThreadStore,
) -> Option<SessionId> {
    if let Some(&(owner, route)) = runtime.fork_cache.get()
        && owner == session
    {
        return route;
    }
    // A worker resumed independently may have no live root in this runtime.
    let owner = ThreadId::from(session);
    let meta = store
        .read_session_meta(LoadThreadHistoryParams {
            thread_id: owner,
            include_archived: true,
        })
        .await
        .ok()?;
    if meta.id != owner || meta.session_id != session || meta.source.is_non_root_agent() {
        return None;
    }
    trace_route(meta.forked_from_id?, None, HashSet::from([owner]), store).await
}

pub(super) async fn route(
    history: &InitialHistory,
    forked_from: Option<ThreadId>,
    store: &dyn ThreadStore,
) -> Option<SessionId> {
    let mut parent = forked_from?;
    let head = history
        .get_rollout_items()
        .iter()
        .find_map(|item| match item {
            RolloutItem::SessionMeta(line) => Some(&line.meta),
            _ => None,
        });
    let mut seen = HashSet::new();
    match history {
        InitialHistory::Forked(_) => {}
        InitialHistory::Resumed(resumed) => {
            // A copied rollout may also contain older, inherited session headers.
            let own = head.filter(|meta| meta.id == resumed.conversation_id)?;
            parent = own.forked_from_id?;
            seen.insert(own.id);
        }
        InitialHistory::New | InitialHistory::Cleared => return None,
    }

    trace_route(parent, head, seen, store).await
}

async fn trace_route(
    mut parent: ThreadId,
    head: Option<&SessionMeta>,
    mut seen: HashSet<ThreadId>,
    store: &dyn ThreadStore,
) -> Option<SessionId> {
    // The source header is already in a new fork. Only nested forks and resumes
    // need a store lookup. Never follow a physical history base or an agent edge.
    while seen.insert(parent) {
        let stored;
        let meta = if let Some(source) = head.filter(|meta| meta.id == parent) {
            source
        } else {
            let params = LoadThreadHistoryParams {
                thread_id: parent,
                include_archived: true,
            };
            let Ok(header) = store.read_session_meta(params).await else {
                // A missing parent must not prevent startup. Root session IDs equal thread IDs.
                return Some(parent.into());
            };
            if header.id != parent {
                return None;
            }
            stored = header;
            &stored
        };
        if meta.session_id != SessionId::from(parent) || meta.source.is_non_root_agent() {
            return Some(meta.session_id);
        }
        let Some(next) = meta.forked_from_id else {
            return Some(meta.session_id);
        };
        parent = next;
    }
    None
}
