// SPDX-License-Identifier: AGPL-3.0-or-later
//! `DataBinding` → `GrammarExpr` compiler.
//!
//! Converts healthSpring's typed data payloads into the Grammar of Graphics
//! pipeline for actual rendering.

pub mod describe;
mod normalize;
mod utils;

use petal_tongue_types::{DataBinding, Normalization, ThresholdRange};
use serde_json::Value;

pub use normalize::apply_normalization;

use crate::grammar::{
    CoordinateSystem, FacetLayout, GeometryType, GrammarExpr, ScaleType, VariableBinding,
    VariableRole,
};

/// Compiles `DataBinding` payloads into `GrammarExpr` and data rows for `GrammarCompiler`.
#[derive(Debug, Clone, Default)]
pub struct DataBindingCompiler;

impl DataBindingCompiler {
    /// Convert a `DataBinding` into a `GrammarExpr` and corresponding data rows
    /// suitable for `GrammarCompiler::compile()`.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "single cohesive match over all DataBinding variants"
    )]
    pub fn compile(binding: &DataBinding, domain: Option<&str>) -> (GrammarExpr, Vec<Value>) {
        match binding {
            DataBinding::TimeSeries {
                id,
                label,
                x_values,
                y_values,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Line)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = x_values
                    .iter()
                    .zip(y_values.iter())
                    .map(|(x, y)| serde_json::json!({"x": x, "y": y, "data_id": id}))
                    .collect();
                (expr, data)
            }
            DataBinding::Distribution {
                id, label, values, ..
            } => {
                let (bins, counts) = utils::histogram_bins(values, 20);
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Bar)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = bins
                    .iter()
                    .zip(counts.iter())
                    .enumerate()
                    .map(|(i, (x, y))| serde_json::json!({"x": x, "y": y, "data_id": format!("bin-{i}")}))
                    .collect();
                (expr, data)
            }
            DataBinding::Bar {
                id,
                label,
                categories,
                values,
                unit,
                normalization,
                ..
            } => {
                let title = if unit.is_empty() {
                    label.clone()
                } else {
                    format!("{label} ({unit})")
                };
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Bar)
                    .with_x("x")
                    .with_y("y")
                    .with_title(title.as_str())
                    .with_scale("x", ScaleType::Categorical)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let mut norm_vals = values.clone();
                normalize::apply_normalization(&mut norm_vals, normalization);
                let data: Vec<Value> = categories
                    .iter()
                    .enumerate()
                    .zip(norm_vals.iter())
                    .zip(values.iter())
                    .map(|(((i, cat), nv), orig)| {
                        serde_json::json!({"x": i, "y": nv, "label": cat, "original_value": orig, "data_id": cat})
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::Gauge {
                id,
                label,
                value,
                min,
                max,
                unit,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Arc)
                    .with_x("x")
                    .with_y("y")
                    .with_title(format!("{label}: {value:.1} {unit}"));
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let normalized = if (max - min).abs() > f64::EPSILON {
                    (*value - min) / (max - min)
                } else {
                    0.5
                };
                let data = vec![
                    serde_json::json!({"x": 0, "y": normalized, "label": label, "data_id": id}),
                ];
                (expr, data)
            }
            DataBinding::Spectrum {
                id,
                label,
                frequencies,
                amplitudes,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Area)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = frequencies
                    .iter()
                    .zip(amplitudes.iter())
                    .map(|(x, y)| serde_json::json!({"x": x, "y": y, "data_id": id}))
                    .collect();
                (expr, data)
            }
            DataBinding::Heatmap {
                id,
                label,
                x_labels,
                y_labels,
                values,
                normalization,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Tile)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Categorical)
                    .with_scale("y", ScaleType::Categorical);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let cols = x_labels.len();
                let mut norm_vals = values.clone();
                normalize::normalize_heatmap_columns(&mut norm_vals, cols, normalization);
                let mut data: Vec<Value> = Vec::with_capacity(y_labels.len() * cols);
                for (row, y_label) in y_labels.iter().enumerate() {
                    for (col, x_label) in x_labels.iter().enumerate() {
                        let val = norm_vals.get(row * cols + col).copied().unwrap_or(0.0);
                        let orig = values.get(row * cols + col).copied().unwrap_or(0.0);
                        data.push(serde_json::json!({
                            "x": col, "y": row, "value": val,
                            "original_value": orig,
                            "x_label": x_label, "y_label": y_label,
                            "data_id": format!("{x_label}:{y_label}")
                        }));
                    }
                }
                (expr, data)
            }
            DataBinding::Scatter {
                id,
                label,
                x,
                y,
                point_labels,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Point)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = x
                    .iter()
                    .zip(y.iter())
                    .enumerate()
                    .map(|(i, (xi, yi))| {
                        let did = point_labels
                            .get(i)
                            .cloned()
                            .unwrap_or_else(|| format!("pt-{i}"));
                        serde_json::json!({"x": xi, "y": yi, "data_id": did})
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::Scatter3D {
                id,
                label,
                x,
                y,
                z,
                point_labels,
                ..
            } => {
                let mut expr = GrammarExpr::new(id.as_str(), GeometryType::Point)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str());
                expr.coordinate = CoordinateSystem::Perspective3D;
                expr.variables.push(VariableBinding {
                    name: "z".to_owned(),
                    field: "z".to_owned(),
                    role: VariableRole::Z,
                });
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = x
                    .iter()
                    .zip(y.iter())
                    .zip(z.iter())
                    .enumerate()
                    .map(|(i, ((xi, yi), zi))| {
                        let label = point_labels.get(i).map_or("", std::string::String::as_str);
                        let did = if label.is_empty() { format!("pt-{i}") } else { label.to_string() };
                        serde_json::json!({"x": xi, "y": yi, "z": zi, "label": label, "data_id": did})
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::FieldMap {
                id,
                label,
                grid_x,
                grid_y,
                values,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Tile)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let cols = grid_x.len();
                let data: Vec<Value> = grid_y
                    .iter()
                    .enumerate()
                    .flat_map(|(row, gy)| {
                        grid_x.iter().enumerate().map(move |(col, gx)| {
                            let val = values.get(row * cols + col).copied().unwrap_or(0.0);
                            serde_json::json!({"x": gx, "y": gy, "value": val, "data_id": format!("({gx},{gy})")})
                        })
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::GameScene { id, label, scene } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Tile)
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                (expr, vec![scene.clone()])
            }
            DataBinding::Soundscape {
                id,
                label,
                definition,
            } => {
                let expr =
                    GrammarExpr::new(id.as_str(), GeometryType::Area).with_title(label.as_str());
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                (expr, vec![definition.clone()])
            }
            DataBinding::GenomeTrack {
                id,
                label,
                tracks,
                segments,
                ..
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Tile)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Categorical);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = segments
                    .iter()
                    .filter_map(|seg| {
                        let track = seg.get("track").and_then(Value::as_str).unwrap_or_default();
                        let track_idx = tracks.iter().position(|t| t == track).unwrap_or(0);
                        let start = seg.get("start").and_then(Value::as_f64)?;
                        let end = seg.get("end").and_then(Value::as_f64)?;
                        let mid = f64::midpoint(start, end);
                        let name = seg
                            .get("name")
                            .or_else(|| seg.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or(track);
                        Some(serde_json::json!({
                            "x": mid,
                            "y": track_idx,
                            "value": end - start,
                            "x_label": format!("{start:.0}–{end:.0}"),
                            "y_label": track,
                            "label": name,
                            "data_id": name,
                        }))
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::CircularMap {
                id,
                label,
                rings,
                arcs,
                ..
            } => {
                let mut expr = GrammarExpr::new(id.as_str(), GeometryType::Arc)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str());
                expr.coordinate = CoordinateSystem::Polar;
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let data: Vec<Value> = arcs
                    .iter()
                    .filter_map(|arc| {
                        let ring_name = arc
                            .get("ring")
                            .and_then(Value::as_str)
                            .or_else(|| arc.get("ring").and_then(Value::as_u64).map(|_| ""))
                            .unwrap_or_default();
                        let ring_idx = arc.get("ring").and_then(Value::as_u64).map_or_else(
                            || rings.iter().position(|r| r == ring_name).unwrap_or(0),
                            #[expect(
                                clippy::cast_possible_truncation,
                                reason = "ring index fits in usize"
                            )]
                            |idx| idx as usize,
                        );
                        let start = arc.get("start_angle").and_then(Value::as_f64)?;
                        let end = arc.get("end_angle").and_then(Value::as_f64)?;
                        let name = arc
                            .get("label")
                            .and_then(Value::as_str)
                            .or_else(|| arc.get("name").and_then(Value::as_str))
                            .unwrap_or("feature");
                        let category = arc
                            .get("category")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        Some(serde_json::json!({
                            "x": f64::midpoint(start, end),
                            "y": ring_idx,
                            "value": end - start,
                            "label": name,
                            "category": category,
                            "data_id": name,
                        }))
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::ColorGrid {
                id,
                label,
                cols,
                rows,
                colors,
                reveal_fraction,
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Tile)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                #[expect(clippy::cast_precision_loss, reason = "grid indices")]
                #[expect(clippy::cast_possible_truncation, reason = "reveal count within usize")]
                #[expect(clippy::cast_sign_loss, reason = "product is non-negative")]
                let reveal_count =
                    ((cols * rows) as f64 * reveal_fraction.clamp(0.0, 1.0)) as usize;
                let data: Vec<Value> = (0..*rows)
                    .flat_map(|row| {
                        (0..*cols).map(move |col| {
                            let idx = row * cols + col;
                            let rgba = colors.get(idx).copied().unwrap_or([0.5, 0.5, 0.5, 1.0]);
                            let revealed = idx < reveal_count;
                            let [cr, cg, cb, ca] = if revealed {
                                rgba
                            } else {
                                [0.15, 0.15, 0.15, 1.0]
                            };
                            serde_json::json!({
                                "x": col,
                                "y": row,
                                "value": if revealed { 1.0 } else { 0.0 },
                                "r": cr, "g": cg, "b": cb, "a": ca,
                                "data_id": format!("{col}:{row}"),
                            })
                        })
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::FacetedBar {
                id,
                label,
                group_by,
                groups,
                unit: _,
                columns,
                normalization,
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Bar)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Categorical)
                    .with_scale("y", ScaleType::Linear)
                    .with_facet(group_by.as_str(), FacetLayout::Wrap { columns: *columns });
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let norm_values = normalize::normalize_faceted_columns(groups, normalization);
                let data: Vec<Value> = groups
                    .iter()
                    .zip(norm_values.iter())
                    .flat_map(|(g, nv)| {
                        g.categories
                            .iter()
                            .enumerate()
                            .zip(nv.iter())
                            .zip(g.values.iter())
                            .map(move |(((i, cat), norm_v), orig_v)| {
                                serde_json::json!({
                                    "x": i, "y": norm_v, "label": cat,
                                    "original_value": orig_v,
                                    group_by.as_str(): g.key,
                                    "data_id": format!("{}:{}", g.key, cat),
                                })
                            })
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::FacetedGauge {
                id,
                label,
                group_by,
                gauges,
                unit,
                columns,
                normalization,
            } => {
                let expr = GrammarExpr::new(id.as_str(), GeometryType::Arc)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_facet(group_by.as_str(), FacetLayout::Wrap { columns: *columns });
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let mut gauge_vals: Vec<f64> = gauges.iter().map(|g| g.value).collect();
                if *normalization != Normalization::None {
                    normalize::apply_normalization(&mut gauge_vals, normalization);
                }
                let data: Vec<Value> = gauges
                    .iter()
                    .zip(gauge_vals.iter())
                    .map(|(g, norm_v)| {
                        let range = g.max - g.min;
                        let display_y = if *normalization != Normalization::None {
                            *norm_v
                        } else if range.abs() > f64::EPSILON {
                            (g.value - g.min) / range
                        } else {
                            0.5
                        };
                        serde_json::json!({
                            "x": 0, "y": display_y,
                            "label": format!("{}: {:.1} {}", g.key, g.value, unit),
                            "original_value": g.value,
                            group_by.as_str(): g.key,
                            "data_id": &g.key,
                        })
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::Donut {
                id,
                label,
                categories,
                values,
                ..
            } => {
                let total: f64 = values.iter().sum();
                let mut expr = GrammarExpr::new(id.as_str(), GeometryType::Arc)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                expr.coordinate = CoordinateSystem::Polar;
                let expr = if let Some(d) = domain {
                    expr.with_domain(d)
                } else {
                    expr
                };
                let mut angle = 0.0_f64;
                let data: Vec<Value> = categories
                    .iter()
                    .zip(values.iter())
                    .map(|(cat, val)| {
                        let fraction = if total > 0.0 { val / total } else { 0.0 };
                        let start = angle;
                        angle += fraction * 360.0;
                        serde_json::json!({
                            "x": start, "y": angle,
                            "value": val, "fraction": fraction,
                            "label": cat, "data_id": cat,
                        })
                    })
                    .collect();
                (expr, data)
            }
            DataBinding::ForceGraph {
                id,
                label,
                nodes,
                edges,
                width,
                height,
            } => {
                // Fruchterman-Reingold force layout computed here in Rust.
                // Positions nodes, then emits point + line primitives.
                let n = nodes.len();
                let id_to_idx: std::collections::HashMap<&str, usize> = nodes
                    .iter()
                    .enumerate()
                    .map(|(i, n)| (n.id.as_str(), i))
                    .collect();

                // Initial circular layout
                #[expect(clippy::cast_precision_loss)]
                let mut positions: Vec<(f64, f64)> = (0..n)
                    .map(|i| {
                        let angle = 2.0 * std::f64::consts::PI * (i as f64) / (n.max(1) as f64);
                        let r = width.min(*height) * 0.35;
                        (width / 2.0 + r * angle.cos(), height / 2.0 + r * angle.sin())
                    })
                    .collect();

                // Fruchterman-Reingold iterations
                #[expect(clippy::cast_precision_loss)]
                let k = (width * height / n.max(1) as f64).sqrt();
                let iterations = 80;

                for iter in 0..iterations {
                    #[expect(clippy::cast_precision_loss)]
                    let temp = 0.1 * width * (1.0 - f64::from(iter) / f64::from(iterations));
                    let mut disp = vec![(0.0_f64, 0.0_f64); n];

                    // Repulsive forces
                    for i in 0..n {
                        for j in (i + 1)..n {
                            let dx = positions[i].0 - positions[j].0;
                            let dy = positions[i].1 - positions[j].1;
                            let dist = dx.hypot(dy).max(1.0);
                            let force = k * k / dist;
                            let fx = (dx / dist) * force;
                            let fy = (dy / dist) * force;
                            disp[i].0 += fx;
                            disp[i].1 += fy;
                            disp[j].0 -= fx;
                            disp[j].1 -= fy;
                        }
                    }

                    // Attractive forces
                    for edge in edges {
                        let Some(&si) = id_to_idx.get(edge.source.as_str()) else {
                            continue;
                        };
                        let Some(&ti) = id_to_idx.get(edge.target.as_str()) else {
                            continue;
                        };
                        let dx = positions[si].0 - positions[ti].0;
                        let dy = positions[si].1 - positions[ti].1;
                        let dist = dx.hypot(dy).max(1.0);
                        let force = dist * dist / k * edge.weight;
                        let fx = (dx / dist) * force;
                        let fy = (dy / dist) * force;
                        disp[si].0 -= fx;
                        disp[si].1 -= fy;
                        disp[ti].0 += fx;
                        disp[ti].1 += fy;
                    }

                    // Apply with temperature
                    for i in 0..n {
                        let (dx, dy) = disp[i];
                        let dist = dx.hypot(dy).max(0.001);
                        let scale = temp.min(dist) / dist;
                        positions[i].0 = dx.mul_add(scale, positions[i].0).clamp(40.0, width - 40.0);
                        positions[i].1 = dy.mul_add(scale, positions[i].1).clamp(40.0, height - 40.0);
                    }
                }

                // Build grammar: scatter plot of positioned nodes + lines for edges
                let mut expr = GrammarExpr::new(id.as_str(), GeometryType::Point)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                if let Some(d) = domain {
                    expr = expr.with_domain(d);
                }

                let mut data: Vec<Value> = Vec::with_capacity(n + edges.len());

                // Edges as line segments
                for edge in edges {
                    if let (Some(&si), Some(&ti)) = (
                        id_to_idx.get(edge.source.as_str()),
                        id_to_idx.get(edge.target.as_str()),
                    ) {
                        data.push(serde_json::json!({
                            "x": positions[si].0, "y": positions[si].1,
                            "x2": positions[ti].0, "y2": positions[ti].1,
                            "type": "edge", "relation": edge.relation,
                            "flow": edge.flow,
                            "data_id": format!("e-{}-{}", edge.source, edge.target),
                        }));
                    }
                }

                // Nodes as positioned points
                for (i, node) in nodes.iter().enumerate() {
                    data.push(serde_json::json!({
                        "x": positions[i].0, "y": positions[i].1,
                        "type": "node",
                        "label": node.label,
                        "kind": node.kind,
                        "tier": node.tier,
                        "data_id": node.id,
                        "metadata": node.metadata,
                    }));
                }

                (expr, data)
            }
            DataBinding::Chord {
                id,
                label,
                categories,
                flows,
                ..
            } => {
                // Chord diagram: arcs for categories, curves for flows
                let n = categories.len();
                let totals: Vec<f64> = (0..n)
                    .map(|i| (0..n).map(|j| flows.get(i * n + j).copied().unwrap_or(0.0)).sum())
                    .collect();
                let grand_total: f64 = totals.iter().sum();

                let mut expr = GrammarExpr::new(id.as_str(), GeometryType::Arc)
                    .with_x("x")
                    .with_y("y")
                    .with_title(label.as_str())
                    .with_scale("x", ScaleType::Linear)
                    .with_scale("y", ScaleType::Linear);
                expr.coordinate = CoordinateSystem::Polar;
                if let Some(d) = domain {
                    expr = expr.with_domain(d);
                }

                let mut data: Vec<Value> = Vec::new();

                // Category arcs
                let mut angle = 0.0_f64;
                let mut arc_starts = Vec::with_capacity(n);
                for (i, cat) in categories.iter().enumerate() {
                    let fraction = if grand_total > 0.0 {
                        totals[i] / grand_total
                    } else {
                        1.0 / n.max(1) as f64
                    };
                    let start = angle;
                    angle += fraction * 360.0;
                    arc_starts.push(start);
                    data.push(serde_json::json!({
                        "x": start, "y": angle,
                        "type": "arc",
                        "label": cat, "data_id": cat,
                        "value": totals[i],
                    }));
                }

                // Flow chords (non-zero flows between categories)
                for i in 0..n {
                    for j in 0..n {
                        let flow = flows.get(i * n + j).copied().unwrap_or(0.0);
                        if flow > 0.0 && i != j {
                            data.push(serde_json::json!({
                                "x": arc_starts[i], "y": arc_starts[j],
                                "type": "chord",
                                "from": categories[i], "to": categories[j],
                                "value": flow,
                                "data_id": format!("chord-{}-{}", categories[i], categories[j]),
                            }));
                        }
                    }
                }

                (expr, data)
            }
        }
    }

    /// Compile with optional threshold ranges that color Heatmap/FieldMap cells
    /// by status (normal/warning/critical) instead of continuous intensity.
    #[must_use]
    pub fn compile_with_thresholds(
        binding: &DataBinding,
        domain: Option<&str>,
        thresholds: &[ThresholdRange],
    ) -> (GrammarExpr, Vec<Value>) {
        let (expr, data) = Self::compile(binding, domain);
        if thresholds.is_empty() {
            return (expr, data);
        }
        let needs_status = matches!(
            binding,
            DataBinding::Heatmap { .. } | DataBinding::FieldMap { .. }
        );
        if !needs_status {
            return (expr, data);
        }
        let data = data
            .into_iter()
            .map(|mut row| {
                if let Some(val) = row.get("value").and_then(Value::as_f64) {
                    let status = utils::resolve_threshold_status(val, thresholds);
                    if let Value::Object(ref mut map) = row {
                        map.insert("status".to_owned(), Value::String(status.to_string()));
                    }
                }
                row
            })
            .collect();
        (expr, data)
    }

    /// Compile a batch of `DataBindings` into a Vec of (`GrammarExpr`, data) pairs.
    #[must_use]
    pub fn compile_batch(
        bindings: &[DataBinding],
        domain: Option<&str>,
    ) -> Vec<(GrammarExpr, Vec<Value>)> {
        bindings.iter().map(|b| Self::compile(b, domain)).collect()
    }

    /// Compile a batch with threshold ranges applied to heatmap/fieldmap bindings.
    #[must_use]
    pub fn compile_batch_with_thresholds(
        bindings: &[DataBinding],
        domain: Option<&str>,
        thresholds: &[ThresholdRange],
    ) -> Vec<(GrammarExpr, Vec<Value>)> {
        bindings
            .iter()
            .map(|b| Self::compile_with_thresholds(b, domain, thresholds))
            .collect()
    }
}

#[cfg(test)]
mod tests;
