use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use tokio::time::{Duration, sleep};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolType {
    Hash,
    Sort,
    Sleep,
    ValidateGraph,
}

pub async fn execute(tool: &ToolType, payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    let jitter_ms = rand::rng().random_range(10..=50);

    match tool {
        ToolType::Hash => {
            let input = payload
                .get("input")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing field 'input' (string)".to_string())?;

            sleep(Duration::from_millis(50 + jitter_ms)).await;

            let mut hasher = Sha256::new();
            hasher.update(input.as_bytes());
            let hash_bytes = hasher.finalize();
            let digest: String = hash_bytes.iter().map(|b| format!("{b:02x}")).collect();

            Ok(serde_json::json!({ "hash": digest }))
        }
        ToolType::Sort => {
            let numbers = payload
                .get("numbers")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing field 'numbers' (array)".to_string())?;

            let mut nums: Vec<f64> = numbers
                .iter()
                .map(|v| v.as_f64().ok_or_else(|| "array elements must be numbers".to_string()))
                .collect::<Result<Vec<_>, _>>()?;

            sleep(Duration::from_millis(100 + jitter_ms)).await;

            nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

            Ok(serde_json::json!({ "sorted": nums }))
        }
        ToolType::Sleep => {
            let duration_ms = payload
                .get("duration_ms")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| "missing field 'duration_ms' (integer)".to_string())?;

            sleep(Duration::from_millis(duration_ms + jitter_ms)).await;

            Ok(serde_json::json!({ "slept_ms": duration_ms }))
        }
        ToolType::ValidateGraph => {
            let nodes = payload
                .get("nodes")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing field 'nodes' (array)".to_string())?;

            let edges = payload
                .get("edges")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing field 'edges' (array)".to_string())?;

            let node_strs: Vec<String> = nodes
                .iter()
                .map(|v| {
                    v.as_str()
                        .ok_or_else(|| "nodes must be strings".to_string())
                        .map(|s| s.to_string())
                })
                .collect::<Result<Vec<_>, _>>()?;

            let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
            for n in &node_strs {
                adj.insert(n.as_str(), Vec::new());
            }

            let mut parsed_edges: Vec<(String, String)> = Vec::new();
            for edge in edges {
                let pair = edge
                    .as_array()
                    .ok_or_else(|| "each edge must be [from, to]".to_string())?;
                if pair.len() != 2 {
                    return Err("each edge must have exactly 2 elements".to_string());
                }
                let from = pair[0]
                    .as_str()
                    .ok_or_else(|| "edge nodes must be strings".to_string())?
                    .to_string();
                let to = pair[1]
                    .as_str()
                    .ok_or_else(|| "edge nodes must be strings".to_string())?
                    .to_string();
                parsed_edges.push((from, to));
            }

            for (from, to) in &parsed_edges {
                adj.entry(from.as_str()).or_default().push(to.as_str());
            }

            sleep(Duration::from_millis(jitter_ms)).await;

            let is_dag = !has_cycle(&node_strs, &adj);

            Ok(serde_json::json!({
                "is_dag": is_dag,
                "node_count": node_strs.len(),
                "edge_count": parsed_edges.len()
            }))
        }
    }
}

fn has_cycle(nodes: &[String], adj: &HashMap<&str, Vec<&str>>) -> bool {
    let mut visited = HashSet::new();
    let mut on_stack = HashSet::new();

    for node in nodes {
        if !visited.contains(node.as_str()) && dfs(node.as_str(), adj, &mut visited, &mut on_stack) {
            return true;
        }
    }
    false
}

fn dfs<'a>(
    node: &'a str,
    adj: &HashMap<&'a str, Vec<&'a str>>,
    visited: &mut HashSet<&'a str>,
    on_stack: &mut HashSet<&'a str>,
) -> bool {
    visited.insert(node);
    on_stack.insert(node);

    if let Some(neighbors) = adj.get(node) {
        for &neighbor in neighbors {
            if !visited.contains(neighbor) {
                if dfs(neighbor, adj, visited, on_stack) {
                    return true;
                }
            } else if on_stack.contains(neighbor) {
                return true;
            }
        }
    }

    on_stack.remove(node);
    false
}
