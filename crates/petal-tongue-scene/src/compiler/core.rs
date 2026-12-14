// SPDX-License-Identifier: AGPL-3.0-or-later

//! Primary compile path: grammar + tabular data → [`SceneGraph`](crate::scene_graph::SceneGraph).

use serde_json::Value;

use crate::domain_palette::palette_for_domain;
use crate::grammar::{CoordinateSystem, GrammarExpr, ScaleType};
use crate::math::{Axes, MathObject};
use crate::primitive::{AnchorPoint, LineCap, LineJoin, Primitive, StrokeStyle};
use crate::scene_graph::{SceneGraph, SceneNode};
use crate::transform::Camera;

use super::GrammarCompiler;
use super::geometry::compile_geometry;
use super::utils::{x_field, y_field};

impl GrammarCompiler {
    /// Compile grammar expression and data into a scene graph.
    pub fn compile(&self, expr: &GrammarExpr, data: &[Value]) -> SceneGraph {
        let mut graph = SceneGraph::new();

        // Set camera based on coordinate system: Perspective3D → perspective, else orthographic
        if expr.coordinate == CoordinateSystem::Perspective3D {
            graph.set_camera(Camera::perspective(
                crate::transform::Transform3D::translate(0.0, 0.0, 5.0),
                4.0 / 3.0,
            ));
        }

        let x_field = x_field(expr);
        let y_field = y_field(expr);

        let palette = expr
            .domain
            .as_deref()
            .map_or_else(|| palette_for_domain("measurement"), palette_for_domain);

        let mut points: Vec<[f64; 2]> = Vec::new();
        for (i, obj) in data.iter().enumerate() {
            let obj = obj.as_object();
            #[expect(clippy::cast_precision_loss, reason = "fallback index: f64 sufficient")]
            let x = obj
                .and_then(|o| x_field.and_then(|f| super::utils::get_number(o, f)))
                .unwrap_or(i as f64);
            let y = obj
                .and_then(|o| y_field.and_then(|f| super::utils::get_number(o, f)))
                .unwrap_or(0.0);
            points.push([x, y]);
        }

        let categorical_x = expr.scales.iter().any(|scale| {
            scale.variable == "x" && scale.scale_type == ScaleType::Categorical
        });
        let mut axes = if categorical_x {
            let labels: Vec<String> = data
                .iter()
                .map(|row| {
                    row.get("label")
                        .and_then(Value::as_str)
                        .or_else(|| row.get("x").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_owned()
                })
                .collect();
            let ys: Vec<f64> = points.iter().map(|point| point[1]).collect();
            Axes::from_categories(&labels, &ys)
        } else {
            Axes::from_data(&points)
        };
        let ink = palette.chart_bg.ink_on();
        axes.color = ink;

        let stroke = StrokeStyle {
            color: palette.primary,
            width: 1.5,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
        };

        let primitives = compile_geometry(expr, data, &points, &axes, palette, &stroke);

        let axes_prims = axes.to_primitives();
        let mut main_prims = primitives;
        main_prims.extend(axes_prims);

        let background = SceneNode::new("chart-background").with_primitive(Primitive::Rect {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 600.0,
            fill: Some(palette.chart_bg),
            stroke: None,
            corner_radius: 0.0,
            data_id: Some("chart-background".to_owned()),
        });
        graph.add_to_root(background);

        let main_node = SceneNode::new("main").with_primitives(main_prims);
        graph.add_to_root(main_node);

        if let Some(ref title) = expr.title {
            let title_node = SceneNode::new("title").with_primitive(Primitive::Text {
                x: axes.origin.0 + axes.width / 2.0,
                y: axes.origin.1 - axes.height - 20.0,
                content: title.clone(),
                font_size: 16.0,
                color: ink,
                anchor: AnchorPoint::BottomCenter,
                bold: true,
                italic: false,
                data_id: None,
            });
            graph.add_to_root(title_node);
        }

        graph
    }
}
