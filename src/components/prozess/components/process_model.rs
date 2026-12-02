//! Erzeugt aus den Schritten automatisch ein Diagramm nach BPMN 2.0.
//!
//! Ein Pool pro Prozess, eine Bahn pro Rolle. Schritte werden je nach Element als Aufgabe (mit
//! Aufgabentyp und Wiederholung), Teilprozess oder Zwischenereignis gezeichnet, Verzweigungen als
//! exklusives oder paralleles Gateway mit passender Zusammenführung.

use leptos::prelude::*;

use crate::backend::prozess::model::{ProcessStep, child_steps, has_branches};

/// Breite des Pool-Kopfes (links bzw. oben).
const POOL_W: f64 = 30.0;
/// Breite des Bahn-Kopfes (links bzw. oben).
const LANE_LABEL_W: f64 = 36.0;
const BOX_W: f64 = 140.0;
const BOX_H: f64 = 72.0;
const EVENT_R: f64 = 14.0;
/// Position der ersten Spalte in Flussrichtung (nach dem Bahn-Kopf und dem Startereignis).
const FIRST_U: f64 = LANE_LABEL_W + 80.0;
/// Halbe Diagonale der Gateway-Raute.
const GW_HALF: f64 = 20.0;
/// Zusätzlicher Platz nach einem Endpunkt für das Endereignis.
const END_SPACE: f64 = 60.0;
/// Abstand vom Ereignis-Mittelpunkt zur Kante der Aufgabe.
const EVENT_GAP: f64 = 36.0;
const NO_ROLE: &str = "Ohne Rolle";

/// Ausrichtung des Diagramms und die davon abhängigen Masse.
///
/// Das Layout rechnet in zwei Richtungen: `u` ist die Flussrichtung (horizontal: nach rechts,
/// vertikal: nach unten), `v` die Querrichtung, in der Bahnen und Ebenen aufeinander folgen
/// (horizontal: nach unten, vertikal: nach rechts). Erst beim Zeichnen wird auf x/y abgebildet.
#[derive(Clone, Copy)]
struct Geo {
    vertical: bool,
    /// Mindestgrösse einer Bahn quer zum Fluss (ein einzelner Prozessstrom).
    lane: f64,
    /// Lage der Ebene 0 innerhalb der Bahn, quer zum Fluss.
    lane_center: f64,
    /// Abstand pro Ebene; die beiden Ströme einer Verzweigung liegen mindestens zwei Ebenen auseinander.
    level: f64,
    /// Länge einer Aufgaben-Spalte inkl. Abstand zur nächsten.
    col: f64,
    /// Länge einer Spalte mit Zwischenereignis.
    event_col: f64,
    /// Spalte der Verzweigung (Platz für die Frage).
    split_col: f64,
    /// Spalte der Zusammenführung.
    join_col: f64,
    /// Ausdehnung einer Aufgabe in Fluss- bzw. Querrichtung.
    box_u: f64,
    box_v: f64,
}

impl Geo {
    fn new(vertical: bool) -> Self {
        if vertical {
            // Datenobjekte stehen rechts der Aufgabe, deshalb sind die Bahnen breiter.
            Self {
                vertical,
                lane: 290.0,
                lane_center: 95.0,
                level: 270.0,
                col: 130.0,
                event_col: 90.0,
                split_col: 100.0,
                join_col: 80.0,
                box_u: BOX_H,
                box_v: BOX_W,
            }
        } else {
            Self {
                vertical,
                lane: 150.0,
                lane_center: 75.0,
                level: 80.0,
                col: 180.0,
                event_col: 100.0,
                split_col: 140.0,
                join_col: 80.0,
                box_u: BOX_W,
                box_v: BOX_H,
            }
        }
    }

    /// Punkt in Fluss-/Querrichtung → Bildschirmkoordinaten.
    fn pt(&self, u: f64, v: f64) -> (f64, f64) {
        if self.vertical { (v, u) } else { (u, v) }
    }

    /// Rechteck in Fluss-/Querrichtung → (x, y, Breite, Höhe).
    fn rect(&self, u: f64, v: f64, du: f64, dv: f64) -> (f64, f64, f64, f64) {
        if self.vertical { (v, u, dv, du) } else { (u, v, du, dv) }
    }

    /// Linienzug durch die Punkte; doppelte Punkte fallen weg, damit die Pfeilspitze stimmt.
    fn path(&self, points: &[(f64, f64)]) -> String {
        let mut d = String::new();
        let mut last: Option<(f64, f64)> = None;
        for &(u, v) in points {
            if last == Some((u, v)) {
                continue;
            }
            let (x, y) = self.pt(u, v);
            d.push_str(&format!("{} {x} {y} ", if last.is_none() { "M" } else { "L" }));
            last = Some((u, v));
        }
        d.trim_end().to_string()
    }

    /// Beschriftung "Ja"/"Nein" an der Kante von der Verzweigung zum Strom auf Höhe `v`.
    fn branch_label(&self, split_u: f64, v: f64) -> (f64, f64) {
        if self.vertical { (v + 6.0, split_u + GW_HALF + 12.0) } else { (split_u + 6.0, v - 6.0) }
    }
}

enum NodeKind {
    /// Aufgabe, Teilprozess oder Zwischenereignis.
    Step(ProcessStep),
    /// Verzweigung; bei exklusiven mit der Frage.
    Split { question: String, parallel: bool },
    /// Zusammenführung beider Ströme.
    Join { parallel: bool },
}

/// Ein Element im Diagramm. Die Lage quer zum Fluss ergibt sich erst, wenn die Grösse aller Bahnen
/// bekannt ist: Bahn (Rolle) plus Ebene innerhalb der Bahn.
struct Node {
    kind: NodeKind,
    /// Beginn der Spalte in Flussrichtung.
    u: f64,
    lane: usize,
    level: i32,
}

impl Node {
    fn width(&self, geo: &Geo) -> f64 {
        match &self.kind {
            NodeKind::Step(step) if step.is_event() => 2.0 * EVENT_R,
            NodeKind::Step(_) => geo.box_u,
            NodeKind::Split { .. } => geo.split_col,
            NodeKind::Join { .. } => geo.join_col,
        }
    }

    fn center_u(&self, geo: &Geo) -> f64 {
        self.u + self.width(geo) / 2.0
    }

    /// Halbe Ausdehnung in Flussrichtung.
    fn half_u(&self, geo: &Geo) -> f64 {
        match &self.kind {
            NodeKind::Step(step) if step.is_event() => EVENT_R,
            NodeKind::Step(_) => geo.box_u / 2.0,
            _ => GW_HALF,
        }
    }

    /// Halbe Ausdehnung quer zum Fluss.
    fn half_v(&self, geo: &Geo) -> f64 {
        match &self.kind {
            NodeKind::Step(step) if step.is_event() => EVENT_R,
            NodeKind::Step(_) => geo.box_v / 2.0,
            _ => GW_HALF,
        }
    }

    /// Länge, um die die nächste Spalte in Flussrichtung rückt.
    fn advance(&self, geo: &Geo) -> f64 {
        match &self.kind {
            NodeKind::Step(step) if step.is_event() => geo.event_col,
            NodeKind::Step(_) => geo.col,
            _ => self.width(geo),
        }
    }
}

/// Einer der beiden Ströme einer Verzweigung.
struct Branch {
    split: usize,
    /// Fehlt, wenn beide Zweige mit einem Endpunkt enden.
    join: Option<usize>,
    /// Erster und letzter Schritt; `None`, wenn der Zweig leer ist. Der letzte fehlt, wenn der
    /// Zweig mit einem Endpunkt endet.
    steps: Option<(usize, Option<usize>)>,
    /// Ebene des Stroms (für leere Zweige die Linie in der Bahn der Verzweigung).
    level: i32,
    /// Beschriftung der Kante ("Ja"/"Nein"); bei parallelen Verzweigungen keine.
    label: Option<&'static str>,
}

/// Endereignis nach einem Element.
struct End {
    node: usize,
    event: String,
    label: String,
}

/// Platzbedarf quer zum Fluss (Ebenen vor bzw. nach dem eigenen Strom).
#[derive(Clone, Copy, Default)]
struct Extent {
    above: i32,
    below: i32,
}

/// Abstand der beiden Ströme zur Mitte, sodass sich ihre Teilbäume nicht überlappen.
fn branch_distance(yes: Extent, no: Extent) -> i32 {
    yes.below.max(no.above) + 1
}

fn sequence_extent(all: &[ProcessStep], group: &[ProcessStep]) -> Extent {
    group.iter().fold(Extent::default(), |acc, step| {
        let e = element_extent(all, step);
        Extent { above: acc.above.max(e.above), below: acc.below.max(e.below) }
    })
}

fn element_extent(all: &[ProcessStep], step: &ProcessStep) -> Extent {
    if !has_branches(all, step) {
        return Extent::default();
    }
    let yes = sequence_extent(all, &child_steps(all, Some(step.id), Some("Ja")));
    let no = sequence_extent(all, &child_steps(all, Some(step.id), Some("Nein")));
    let d = branch_distance(yes, no);
    Extent { above: d + yes.above, below: d + no.below }
}

/// Ordnet die Elemente an: Die beiden Ströme einer Verzweigung laufen parallel, der erste vor
/// (oberhalb bzw. links) und der zweite nach dem Strom der Verzweigung, das Gateway steht genau in
/// der Mitte. Bahnen wachsen mit der Zahl der benötigten Ebenen.
struct Layout<'a> {
    all: &'a [ProcessStep],
    geo: Geo,
    nodes: Vec<Node>,
    sequence_edges: Vec<(usize, usize)>,
    branches: Vec<Branch>,
    lanes: Vec<String>,
    /// Kleinste und grösste belegte Ebene je Bahn.
    lane_levels: Vec<(i32, i32)>,
    ends: Vec<End>,
    /// Element des als Startpunkt markierten Schritts.
    start: Option<usize>,
    u: f64,
}

impl<'a> Layout<'a> {
    fn new(all: &'a [ProcessStep], geo: Geo) -> Self {
        Self {
            all,
            geo,
            nodes: Vec::new(),
            sequence_edges: Vec::new(),
            branches: Vec::new(),
            lanes: Vec::new(),
            lane_levels: Vec::new(),
            ends: Vec::new(),
            start: None,
            u: FIRST_U,
        }
    }

    fn lane(&mut self, step: &ProcessStep) -> usize {
        let name = lane_name(step);
        match self.lanes.iter().position(|l| *l == name) {
            Some(index) => index,
            None => {
                self.lanes.push(name);
                self.lane_levels.push((0, 0));
                self.lanes.len() - 1
            }
        }
    }

    fn occupy(&mut self, lane: usize, level: i32) {
        let (min, max) = &mut self.lane_levels[lane];
        *min = (*min).min(level);
        *max = (*max).max(level);
    }

    fn push(&mut self, kind: NodeKind, lane: usize, level: i32) -> usize {
        let node = Node { kind, u: self.u, lane, level };
        self.u += node.advance(&self.geo);
        self.occupy(lane, level);
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    /// Setzt nach dem Element ein Endereignis und schafft Platz dafür.
    fn end_at(&mut self, node: usize, step: &ProcessStep) {
        self.ends.push(End { node, event: step.end_event.clone(), label: step.end_label.clone() });
        self.u += END_SPACE;
    }

    /// Legt eine Folge von Schritten auf einer Ebene an; liefert erstes und letztes Element.
    /// Das letzte fehlt, wenn die Folge mit einem Endpunkt endet.
    fn sequence(&mut self, group: Vec<ProcessStep>, level: i32) -> Option<(usize, Option<usize>)> {
        let mut bounds: Option<(usize, Option<usize>)> = None;
        for step in group {
            let (entry, exit) = self.element(step, level);
            bounds = match bounds {
                Some((first, previous)) => {
                    // Nach einem Endpunkt führt kein Pfeil zum nächsten Schritt.
                    if let Some(previous) = previous {
                        self.sequence_edges.push((previous, entry));
                    }
                    Some((first, exit))
                }
                None => Some((entry, exit)),
            };
        }
        bounds
    }

    /// Liefert Eingang und Ausgang des Elements; der Ausgang fehlt bei einem Endpunkt.
    fn element(&mut self, step: ProcessStep, level: i32) -> (usize, Option<usize>) {
        let lane = self.lane(&step);
        let branching = has_branches(self.all, &step);
        let parallel = step.is_parallel();
        let question = step.condition.clone();
        let id = step.id;
        let info = step.clone();

        let task = self.push(NodeKind::Step(step), lane, level);
        if info.is_start {
            self.start = Some(task);
        }
        if !branching {
            if info.is_end {
                self.end_at(task, &info);
                return (task, None);
            }
            return (task, Some(task));
        }

        let yes_steps = child_steps(self.all, Some(id), Some("Ja"));
        let no_steps = child_steps(self.all, Some(id), Some("Nein"));
        let d = branch_distance(
            sequence_extent(self.all, &yes_steps),
            sequence_extent(self.all, &no_steps),
        );

        let split = self.push(NodeKind::Split { question, parallel }, lane, level);
        self.sequence_edges.push((task, split));

        let branch_u = self.u;
        let yes = self.sequence(yes_steps, level - d);
        let yes_end = self.u;
        self.u = branch_u;
        let no = self.sequence(no_steps, level + d);
        self.u = self.u.max(yes_end);

        // Endet jeder Zweig mit einem Endpunkt, gibt es nichts zusammenzuführen.
        let ends_in = |steps: Option<(usize, Option<usize>)>| matches!(steps, Some((_, None)));
        let join = if ends_in(yes) && ends_in(no) {
            None
        } else {
            Some(self.push(NodeKind::Join { parallel }, lane, level))
        };
        let labels = if parallel { [None, None] } else { [Some("Ja"), Some("Nein")] };
        for ((steps, branch_level), label) in [(yes, level - d), (no, level + d)].into_iter().zip(labels) {
            if steps.is_none() {
                self.occupy(lane, branch_level);
            }
            self.branches.push(Branch { split, join, steps, level: branch_level, label });
        }
        match join {
            Some(join) if info.is_end => {
                self.end_at(join, &info);
                (task, None)
            }
            Some(join) => (task, Some(join)),
            None => (task, None),
        }
    }
}

/// Zeichnet die Schritte als BPMN-2.0-Diagramm; die Bahnen lassen sich horizontal oder vertikal
/// anordnen.
#[component]
pub fn ProcessModel(name: String, steps: Vec<ProcessStep>) -> impl IntoView {
    let vertical = RwSignal::new(false);
    let button = move |is_vertical: bool, text: &'static str, title: &'static str| {
        view! {
            <button
                class="btn btn-sm join-item"
                class:btn-active=move || vertical.get() == is_vertical
                title=title
                on:click=move |_| vertical.set(is_vertical)
            >
                {text}
            </button>
        }
    };
    let empty = steps.is_empty();
    view! {
        <div class="space-y-3">
            {(!empty).then(|| view! {
                <div class="flex items-center gap-2">
                    <span class="text-sm text-base-content/70">"Bahnen:"</span>
                    <div class="join">
                        {button(false, "Horizontal", "Bahnen untereinander, Ablauf von links nach rechts")}
                        {button(true, "Vertikal", "Bahnen nebeneinander, Ablauf von oben nach unten")}
                    </div>
                </div>
            })}
            {move || diagram(&name, &steps, Geo::new(vertical.get()))}
        </div>
    }
}

fn diagram(name: &str, steps: &[ProcessStep], geo: Geo) -> AnyView {
    let mut layout = Layout::new(steps, geo);
    let Some((first, last)) = layout.sequence(child_steps(steps, None, None), 0) else {
        return view! {
            <p class="text-base-content/60">
                "Sobald du Schritte erfasst, erscheint hier das Prozessmodell."
            </p>
        }
        .into_any();
    };
    // Ohne festgelegten Endpunkt endet der Hauptablauf nach seinem letzten Element.
    if let Some(last) = last {
        layout.ends.push(End { node: last, event: String::new(), label: String::new() });
    }
    // Ohne festgelegten Startpunkt beginnt der Prozess beim ersten Schritt.
    let start = layout.start.unwrap_or(first);
    let Layout { nodes, sequence_edges, branches, lanes, lane_levels, ends, u: end_u, .. } = layout;
    let vertical = geo.vertical;

    // Bahngrösse quer zum Fluss: eine Grundgrösse plus eine Ebene je zusätzlichem Strom.
    let lane_sizes: Vec<f64> = lane_levels
        .iter()
        .map(|&(min, max)| geo.lane + (max - min) as f64 * geo.level)
        .collect();
    let lane_starts: Vec<f64> = lane_sizes
        .iter()
        .scan(0.0, |start, size| {
            let current = *start;
            *start += size;
            Some(current)
        })
        .collect();
    let level_v = |lane: usize, level: i32| {
        lane_starts[lane] + geo.lane_center + (level - lane_levels[lane].0) as f64 * geo.level
    };
    let v = |node: &Node| level_v(node.lane, node.level);
    let cu = |node: &Node| node.center_u(&geo);
    // Eingang und Ausgang eines Elements in Flussrichtung.
    let entry = |node: &Node| (cu(node) - node.half_u(&geo), v(node));
    let exit = |node: &Node| (cu(node) + node.half_u(&geo), v(node));

    let cross: f64 = lane_sizes.iter().sum();

    // Endereignisse nach den Endpunkten.
    let end_events: Vec<(f64, f64, f64, String, String)> = ends
        .into_iter()
        .map(|end| {
            let (u, v) = exit(&nodes[end.node]);
            (u, u + EVENT_GAP, v, end.event, end.label)
        })
        .collect();
    let lanes_len = end_events
        .iter()
        .map(|(_, cu, ..)| cu + EVENT_R)
        .fold(end_u, f64::max)
        + 30.0;
    let (width, height) = geo.pt(POOL_W + lanes_len, cross);

    // Startereignis: vor dem Startpunkt; hat dieser schon einen eingehenden Pfeil, seitlich davon.
    let has_incoming = sequence_edges.iter().any(|&(_, to)| to == start)
        || branches.iter().any(|b| matches!(b.steps, Some((first, _)) if first == start));
    let start_node = &nodes[start];
    let (start_event, start_label) = match &start_node.kind {
        NodeKind::Step(step) if step.is_start => (step.start_event.clone(), step.start_label.clone()),
        _ => (String::new(), String::new()),
    };
    let (start_u, start_v, start_path) = if has_incoming {
        let u = match &start_node.kind {
            NodeKind::Step(step) if step.is_event() => cu(start_node),
            // Zum Ende der Aufgabe hin, weil am Anfang das Input-Datenobjekt steht.
            _ => cu(start_node) + start_node.half_u(&geo) - 18.0,
        };
        let edge = v(start_node) - start_node.half_v(&geo);
        let sv = edge - 24.0;
        (u, sv, geo.path(&[(u, sv + EVENT_R), (u, edge)]))
    } else {
        let (u, sv) = entry(start_node);
        let su = u - EVENT_GAP;
        (su, sv, geo.path(&[(su + EVENT_R, sv), (u, sv)]))
    };
    let (start_cx, start_cy) = geo.pt(start_u, start_v);
    let start_label_view = match (vertical, has_incoming) {
        (false, true) => event_label(&start_label, start_cx + EVENT_R + 4.0, start_cy + 4.0, "start"),
        (false, false) => event_label(&start_label, start_cx, start_cy + EVENT_R + 12.0, "middle"),
        (true, true) => event_label(&start_label, start_cx, start_cy - EVENT_R - 18.0, "middle"),
        (true, false) => event_label(&start_label, start_cx + EVENT_R + 6.0, start_cy + 4.0, "start"),
    };

    let lane_views = lanes
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let (lx, ly, lw, lh) = geo.rect(0.0, lane_starts[i], lanes_len, lane_sizes[i]);
            let (hx, hy, hw, hh) = geo.rect(0.0, lane_starts[i], LANE_LABEL_W, lane_sizes[i]);
            let (label_cx, label_cy) = (hx + hw / 2.0, hy + hh / 2.0);
            let rotate = (!vertical).then(|| format!("rotate(-90 {label_cx} {label_cy})"));
            view! {
                <rect x=lx y=ly width=lw height=lh class="fill-base-100 stroke-base-300"/>
                <rect x=hx y=hy width=hw height=hh class="fill-base-200 stroke-base-300"/>
                <text
                    x=label_cx
                    y=label_cy
                    transform=rotate
                    text-anchor="middle"
                    dominant-baseline="middle"
                    font-size="12"
                    font-weight="600"
                    class="fill-base-content"
                >
                    {truncate(name, if vertical { 36 } else { 18 })}
                </text>
            }
        })
        .collect_view();

    // Von einem Gateway aus quer zum Fluss über die seitliche Spitze zur Ebene `tv`.
    let vertex_toward = |gateway: &Node, tv: f64| {
        let (gu, gv) = (cu(gateway), v(gateway));
        if tv < gv {
            (gu, gv - GW_HALF)
        } else if tv > gv {
            (gu, gv + GW_HALF)
        } else {
            (gu + GW_HALF, gv)
        }
    };

    let mut paths: Vec<(String, Option<(f64, f64, &'static str)>)> = sequence_edges
        .iter()
        .map(|&(from, to)| {
            let (su, sv) = exit(&nodes[from]);
            let (tu, tv) = entry(&nodes[to]);
            let mid = su + (tu - su) / 2.0;
            (geo.path(&[(su, sv), (mid, sv), (mid, tv), (tu, tv)]), None)
        })
        .collect();

    for branch in &branches {
        let split = &nodes[branch.split];
        let label_at = |tv: f64, label: &'static str| {
            let (x, y) = geo.branch_label(cu(split), tv);
            (x, y, label)
        };
        match (branch.steps, branch.join) {
            (Some((first, last)), join) => {
                let (tu, tv) = entry(&nodes[first]);
                let (su, sv) = vertex_toward(split, tv);
                paths.push((
                    geo.path(&[(su, sv), (su, tv), (tu, tv)]),
                    branch.label.map(|label| label_at(tv, label)),
                ));

                // Ein Zweig mit Endpunkt führt nicht zurück zur Zusammenführung.
                if let (Some(last), Some(join)) = (last, join) {
                    let join = &nodes[join];
                    let (lu, lv) = exit(&nodes[last]);
                    let (ju, jv) = vertex_toward(join, lv);
                    let back = if jv == lv {
                        geo.path(&[(lu, lv), (cu(join) - GW_HALF, lv)])
                    } else {
                        geo.path(&[(lu, lv), (ju, lv), (ju, jv)])
                    };
                    paths.push((back, None));
                }
            }
            (None, Some(join)) => {
                let join = &nodes[join];
                let lv = level_v(split.lane, branch.level);
                let (su, sv) = vertex_toward(split, lv);
                let (ju, jv) = vertex_toward(join, lv);
                paths.push((
                    geo.path(&[(su, sv), (su, lv), (ju, lv), (ju, jv)]),
                    branch.label.map(|label| label_at(lv, label)),
                ));
            }
            // Ein leerer Zweig hat immer eine Zusammenführung.
            (None, None) => {}
        }
    }

    let edge_views = paths
        .into_iter()
        .map(|(path, label)| {
            view! {
                <path
                    d=path
                    fill="none"
                    stroke-width="1.5"
                    marker-end="url(#bpmn-arrow)"
                    class="stroke-base-content"
                />
                {label.map(|(lx, ly, text)| view! {
                    <text x=lx y=ly font-size="10" font-weight="600" class="fill-base-content/80">{text}</text>
                })}
            }
        })
        .collect_view();

    let node_views = nodes
        .iter()
        .map(|node| {
            let (cx, cy) = geo.pt(cu(node), v(node));
            match &node.kind {
                NodeKind::Step(step) if step.is_event() => intermediate_event_view(step, cx, cy, vertical).into_any(),
                NodeKind::Step(step) => task_view(step, cx - BOX_W / 2.0, cy, vertical).into_any(),
                NodeKind::Split { question, parallel } => {
                    gateway_view(cx, cy, question, *parallel, vertical).into_any()
                }
                NodeKind::Join { parallel } => gateway_view(cx, cy, "", *parallel, vertical).into_any(),
            }
        })
        .collect_view();

    let end_views = end_events
        .into_iter()
        .map(|(u, eu, ev, event, label)| {
            let title = if event.is_empty() { "Endereignis".to_string() } else { format!("Endereignis: {event}") };
            let (cx, cy) = geo.pt(eu, ev);
            let label_view = if vertical {
                event_label(&label, cx + EVENT_R + 6.0, cy + 4.0, "start")
            } else {
                event_label(&label, cx, cy + EVENT_R + 14.0, "middle")
            };
            view! {
                <path
                    d=geo.path(&[(u, ev), (eu - EVENT_R, ev)])
                    stroke-width="1.5"
                    marker-end="url(#bpmn-arrow)"
                    class="stroke-base-content"
                />
                <g>
                    <title>{title}</title>
                    <circle cx=cx cy=cy r=EVENT_R stroke-width="4" class="fill-base-100 stroke-error"/>
                    {event_icon(&event, cx, cy, true)}
                </g>
                {label_view}
            }
        })
        .collect_view();

    let start_title =
        if start_event.is_empty() { "Startereignis".to_string() } else { format!("Startereignis: {start_event}") };
    // Pool-Kopf mit dem Prozessnamen: links (horizontal) bzw. oben (vertikal).
    let (pool_w, pool_h) = geo.pt(POOL_W, cross);
    let (pool_cx, pool_cy) = (pool_w / 2.0, pool_h / 2.0);
    let pool_rotate = (!vertical).then(|| format!("rotate(-90 {pool_cx} {pool_cy})"));
    let (shift_x, shift_y) = geo.pt(POOL_W, 0.0);

    view! {
        <div class="overflow-x-auto rounded-box border border-base-300">
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width=width
                height=height
                viewBox=format!("0 0 {width} {height}")
                class="block"
                role="img"
                aria-label="Prozessmodell"
            >
                <defs>
                    <marker id="bpmn-arrow" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">
                        <path d="M 0 0 L 10 5 L 0 10 z" class="fill-base-content"/>
                    </marker>
                </defs>

                <rect x="0" y="0" width=pool_w height=pool_h class="fill-base-300 stroke-base-content/40"/>
                <text
                    x=pool_cx
                    y=pool_cy
                    transform=pool_rotate
                    text-anchor="middle"
                    dominant-baseline="middle"
                    font-size="13"
                    font-weight="700"
                    class="fill-base-content"
                >
                    {truncate(name, if vertical { 60 } else { 40 })}
                </text>

                <g transform=format!("translate({shift_x} {shift_y})")>
                    {lane_views}

                    // Startereignis
                    <g>
                        <title>{start_title}</title>
                        <circle cx=start_cx cy=start_cy r=EVENT_R stroke-width="2" class="fill-base-100 stroke-success"/>
                        {event_icon(&start_event, start_cx, start_cy, false)}
                    </g>
                    {start_label_view}
                    <path d=start_path stroke-width="1.5" marker-end="url(#bpmn-arrow)" class="stroke-base-content"/>

                    {edge_views}
                    {node_views}
                    {end_views}
                </g>
                <rect x="0" y="0" width=width height=height fill="none" stroke-width="1.5" class="stroke-base-content/40"/>
            </svg>
        </div>
    }
    .into_any()
}

/// Aufgabe mit linker Kante `x` und Mitte `cy`. Datenobjekte stehen horizontal über bzw. unter der
/// Aufgabe, vertikal rechts daneben (oben Input, unten Output), damit die Pfeile frei bleiben.
fn task_view(step: &ProcessStep, x: f64, cy: f64, vertical: bool) -> impl IntoView {
    let top = cy - BOX_H / 2.0;
    let center_x = x + BOX_W / 2.0;
    let lines = wrap(&step.activity, 17, 3);
    let line_count = lines.len() as f64;
    let has_system = !step.system.is_empty();

    // Marker unten in der Mitte: Wiederholung und [+] für Teilprozesse.
    let mut markers: Vec<&str> = Vec::new();
    if !step.loop_type.is_empty() {
        markers.push(step.loop_type.as_str());
    }
    if step.element == "Teilprozess" {
        markers.push("Teilprozess");
    }
    let has_markers = !markers.is_empty();
    let marker_y = top + BOX_H - 11.0;
    let system_y = if has_markers { top + BOX_H - 24.0 } else { top + BOX_H - 10.0 };
    // Text nach oben schieben, wenn unten noch System und Marker stehen.
    let lift = if has_system { 8.0 } else { 0.0 } + if has_markers { 7.0 } else { 0.0 };
    let text_top = cy - (line_count - 1.0) * 7.0 - lift;
    let marker_views = markers
        .iter()
        .enumerate()
        .map(|(i, marker)| {
            let mx = center_x + (i as f64 - (markers.len() as f64 - 1.0) / 2.0) * 16.0;
            marker_view(marker, mx, marker_y)
        })
        .collect_view();

    let kind = match (step.element.as_str(), &step.called_process_name) {
        ("Teilprozess", Some(name)) => format!("Aufruf-Aktivität → {name}"),
        ("Teilprozess", None) => "Teilprozess".to_string(),
        _ if step.task_type.is_empty() => "Aufgabe".to_string(),
        _ => format!("{}-Aufgabe", step.task_type),
    };
    let tooltip = format!(
        "{}\n{kind}\nRolle: {}\nInput: {}\nOutput: {}\nSystem: {}",
        step.activity, step.role, step.input, step.output, step.system
    );
    // Eine Aufruf-Aktivität hat nach BPMN einen dicken Rahmen.
    let border = if step.called_process_id.is_some() { "4" } else { "1.5" };

    // Lage der Datenobjekte (Blatt links oben) und ihre Assoziation zur Aufgabe.
    let (input, output) = if vertical {
        let ox = x + BOX_W + 12.0;
        let (iy, oy) = (top, top + BOX_H - DATA_H);
        (
            (ox, iy, format!("M {ox} {} H {}", iy + DATA_H / 2.0, x + BOX_W)),
            (ox, oy, format!("M {} {} H {}", x + BOX_W, oy + DATA_H / 2.0, ox - 2.0)),
        )
    } else {
        let ox = x + 6.0;
        let mid = ox + DATA_W / 2.0;
        let (iy, oy) = (top - 30.0, top + BOX_H + 8.0);
        (
            (ox, iy, format!("M {mid} {} V {}", iy + DATA_H, iy + DATA_H + 12.0)),
            (ox, oy, format!("M {mid} {} V {oy}", oy - 8.0)),
        )
    };
    let label_max = if vertical { 14 } else { 20 };

    view! {
        <g>
            <title>{tooltip}</title>
            <rect x=x y=top width=BOX_W height=BOX_H rx="10" stroke-width=border class="fill-primary/10 stroke-primary"/>
            {task_type_icon(&step.task_type, x + 8.0, top + 6.0)}
            <text text-anchor="middle" font-size="12" font-weight="600" class="fill-base-content">
                {lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| {
                        view! {
                            <tspan x=center_x y=text_top + i as f64 * 14.0 dominant-baseline="middle">{line}</tspan>
                        }
                    })
                    .collect_view()}
            </text>
            {has_system.then(|| view! {
                <text x=center_x y=system_y text-anchor="middle" font-size="10" font-style="italic" class="fill-base-content/60">
                    {truncate(&step.system, 22)}
                </text>
            })}
            {marker_views}
            <DataObject text=step.input.clone() x=input.0 y=input.1 link=input.2 input=true label_max/>
            <DataObject text=step.output.clone() x=output.0 y=output.1 link=output.2 input=false label_max/>
        </g>
    }
}

/// Zwischenereignis: doppelter Kreis mit Symbol, Bezeichnung darunter (vertikal rechts daneben).
fn intermediate_event_view(step: &ProcessStep, cx: f64, cy: f64, vertical: bool) -> impl IntoView {
    let throwing = matches!(step.event_type.as_str(), "Nachricht senden" | "Signal senden" | "Eskalation");
    let icon = match step.event_type.as_str() {
        "Nachricht empfangen" | "Nachricht senden" => "Nachricht",
        "Signal empfangen" | "Signal senden" => "Signal",
        other => other,
    };
    let lines = wrap(&step.activity, 16, 2);
    let tooltip = format!("{}\nZwischenereignis: {}\nRolle: {}", step.activity, step.event_type, step.role);
    let (label_x, label_y, anchor) = if vertical {
        (cx + EVENT_R + 6.0, cy + 4.0 - (lines.len() as f64 - 1.0) * 6.0, "start")
    } else {
        (cx, cy + EVENT_R + 13.0, "middle")
    };
    view! {
        <g>
            <title>{tooltip}</title>
            <circle cx=cx cy=cy r=EVENT_R stroke-width="1.5" class="fill-base-100 stroke-warning"/>
            <circle cx=cx cy=cy r=EVENT_R - 3.0 stroke-width="1.5" fill="none" class="stroke-warning"/>
            {event_icon(icon, cx, cy, throwing)}
            <text text-anchor=anchor font-size="10" font-weight="600" class="fill-base-content">
                {lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| view! { <tspan x=label_x y=label_y + i as f64 * 12.0>{line}</tspan> })
                    .collect_view()}
            </text>
        </g>
    }
}

/// Beschriftung eines Start- oder Endereignisses.
fn event_label(label: &str, x: f64, y: f64, anchor: &'static str) -> impl IntoView + use<> {
    let lines = wrap(label, 16, 2);
    (!lines.is_empty()).then(|| {
        view! {
            <text text-anchor=anchor font-size="10" class="fill-base-content/80">
                {lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| view! { <tspan x=x y=y + i as f64 * 12.0>{line}</tspan> })
                    .collect_view()}
            </text>
        }
    })
}

/// Symbol im Ereigniskreis; `filled` für auslösende (werfende) Ereignisse und Endereignisse.
fn event_icon(event: &str, cx: f64, cy: f64, filled: bool) -> AnyView {
    let (fill, stroke) = if filled {
        ("fill-base-content", "stroke-base-content")
    } else {
        ("fill-base-100", "stroke-base-content")
    };
    match event {
        "Nachricht" => envelope(cx - 7.0, cy - 5.0, filled).into_any(),
        "Zeitgeber" => view! {
            <circle cx=cx cy=cy r="8" stroke-width="1.2" class="fill-base-100 stroke-base-content"/>
            <path d=format!("M {cx} {} V {cy} H {}", cy - 6.0, cx + 4.0) stroke-width="1.2" fill="none" class="stroke-base-content"/>
        }
        .into_any(),
        "Bedingung" => view! {
            <rect x=cx - 5.0 y=cy - 7.0 width="10" height="14" stroke-width="1.2" class="fill-base-100 stroke-base-content"/>
            <path
                d=format!("M {} {} h 6 M {} {cy} h 6 M {} {} h 6", cx - 3.0, cy - 3.5, cx - 3.0, cx - 3.0, cy + 3.5)
                stroke-width="1"
                class="stroke-base-content"
            />
        }
        .into_any(),
        "Signal" => view! {
            <polygon
                points=format!("{cx},{} {},{} {},{}", cy - 7.0, cx + 7.0, cy + 5.0, cx - 7.0, cy + 5.0)
                stroke-width="1.2"
                class=format!("{fill} {stroke}")
            />
        }
        .into_any(),
        "Eskalation" => view! {
            <path
                d=format!("M {cx} {} L {} {} L {cx} {} L {} {} Z", cy - 8.0, cx + 6.0, cy + 6.0, cy + 1.0, cx - 6.0, cy + 6.0)
                stroke-width="1.2"
                class=format!("{fill} {stroke}")
            />
        }
        .into_any(),
        "Fehler" => view! {
            <path
                d=format!(
                    "M {} {} L {} {} L {} {} L {} {} L {} {} L {} {} Z",
                    cx - 6.0, cy + 7.0, cx - 2.0, cy - 6.0, cx + 2.0, cy + 1.0,
                    cx + 6.0, cy - 7.0, cx + 2.0, cy + 6.0, cx - 2.0, cy - 1.0
                )
                stroke-width="1.2"
                class=format!("{fill} {stroke}")
            />
        }
        .into_any(),
        "Terminierung" => view! { <circle cx=cx cy=cy r="8" class="fill-base-content"/> }.into_any(),
        _ => ().into_any(),
    }
}

/// Briefumschlag; gefüllt für gesendete, leer für empfangene Nachrichten.
fn envelope(x: f64, y: f64, filled: bool) -> impl IntoView {
    let (fill, flap) = if filled {
        ("fill-base-content stroke-base-content", "stroke-base-100")
    } else {
        ("fill-base-100 stroke-base-content", "stroke-base-content")
    };
    view! {
        <rect x=x y=y width="14" height="10" stroke-width="1.2" class=fill/>
        <path d=format!("M {x} {y} L {} {} L {} {y}", x + 7.0, y + 6.0, x + 14.0) fill="none" stroke-width="1.2" class=flap/>
    }
}

/// Symbol des Aufgabentyps oben links in der Aufgabe.
fn task_type_icon(task_type: &str, x: f64, y: f64) -> AnyView {
    match task_type {
        "Benutzer" => view! {
            <circle cx=x + 7.0 cy=y + 4.0 r="3.5" stroke-width="1.2" class="fill-base-100 stroke-base-content"/>
            <path
                d=format!("M {} {} Q {} {} {} {} Z", x + 1.0, y + 15.0, x + 7.0, y + 3.0, x + 13.0, y + 15.0)
                stroke-width="1.2"
                class="fill-base-100 stroke-base-content"
            />
        }
        .into_any(),
        "Manuell" => view! { <text x=x y=y + 12.0 font-size="13" class="fill-base-content">"✋\u{FE0E}"</text> }.into_any(),
        "Service" => view! { <text x=x y=y + 12.0 font-size="14" class="fill-base-content">"⚙\u{FE0E}"</text> }.into_any(),
        "Skript" => view! {
            <path
                d=format!("M {} {y} h 10 l -3 14 h -10 z", x + 3.0)
                stroke-width="1.2"
                class="fill-base-100 stroke-base-content"
            />
            <path
                d=format!("M {} {} h 6 M {} {} h 6 M {} {} h 6", x + 4.0, y + 4.0, x + 3.0, y + 7.0, x + 2.0, y + 10.0)
                stroke-width="1"
                class="stroke-base-content"
            />
        }
        .into_any(),
        "Geschäftsregel" => view! {
            <rect x=x y=y + 1.0 width="15" height="11" stroke-width="1.2" class="fill-base-100 stroke-base-content"/>
            <rect x=x y=y + 1.0 width="15" height="3" class="fill-base-content"/>
            <path
                d=format!("M {x} {} h 15 M {} {} v 8", y + 8.0, x + 5.0, y + 4.0)
                stroke-width="1"
                class="stroke-base-content"
            />
        }
        .into_any(),
        "Senden" => envelope(x, y + 2.0, true).into_any(),
        "Empfangen" => envelope(x, y + 2.0, false).into_any(),
        _ => ().into_any(),
    }
}

/// Marker unten in der Aufgabe (Mittelpunkt `x`, `y`).
fn marker_view(marker: &str, x: f64, y: f64) -> AnyView {
    match marker {
        "Schleife" => view! {
            <path
                d=format!("M {} {} A 5 5 0 1 1 {} {}", x - 3.5, y + 4.0, x + 3.5, y + 4.0)
                fill="none"
                stroke-width="1.3"
                class="stroke-base-content"
            />
            <path d=format!("M {} {} l 0 -4 M {} {} l 4 0", x - 3.5, y + 4.0, x - 3.5, y + 4.0) stroke-width="1.3" class="stroke-base-content"/>
        }
        .into_any(),
        "Mehrfach parallel" => view! {
            <path
                d=format!("M {} {} v 10 M {x} {} v 10 M {} {} v 10", x - 4.0, y - 5.0, y - 5.0, x + 4.0, y - 5.0)
                stroke-width="1.5"
                class="stroke-base-content"
            />
        }
        .into_any(),
        "Mehrfach sequenziell" => view! {
            <path
                d=format!("M {} {} h 10 M {} {y} h 10 M {} {} h 10", x - 5.0, y - 4.0, x - 5.0, x - 5.0, y + 4.0)
                stroke-width="1.5"
                class="stroke-base-content"
            />
        }
        .into_any(),
        "Teilprozess" => view! {
            <rect x=x - 5.0 y=y - 5.0 width="10" height="10" stroke-width="1.2" class="fill-base-100 stroke-base-content"/>
            <path d=format!("M {} {y} h 6 M {x} {} v 6", x - 3.0, y - 3.0) stroke-width="1.2" class="stroke-base-content"/>
        }
        .into_any(),
        _ => ().into_any(),
    }
}

/// Gateway (Raute): exklusiv mit X, parallel mit +. Die Frage steht links oberhalb (vertikal rechts
/// oberhalb), damit die Linien zu den beiden Strömen frei bleiben.
fn gateway_view(cx: f64, cy: f64, question: &str, parallel: bool, vertical: bool) -> impl IntoView {
    let d = 7.0;
    let symbol = if parallel {
        format!("M {} {cy} H {} M {cx} {} V {}", cx - 9.0, cx + 9.0, cy - 9.0, cy + 9.0)
    } else {
        format!("M {} {} L {} {} M {} {} L {} {}", cx - d, cy - d, cx + d, cy + d, cx + d, cy - d, cx - d, cy + d)
    };
    let title = match (parallel, question.is_empty()) {
        (true, _) => "Paralleles Gateway".to_string(),
        (false, true) => "Exklusives Gateway".to_string(),
        (false, false) => format!("Exklusives Gateway: {question}"),
    };
    let lines = wrap(question, 14, 3);
    let line_count = lines.len();
    let (label_x, anchor) = if vertical { (cx + GW_HALF + 6.0, "start") } else { (cx - GW_HALF - 6.0, "end") };
    let label_bottom = cy - 8.0;
    view! {
        <g>
            <title>{title}</title>
            <polygon
                points=format!("{cx},{} {},{cy} {cx},{} {},{cy}", cy - GW_HALF, cx + GW_HALF, cy + GW_HALF, cx - GW_HALF)
                stroke-width="1.5"
                class="fill-warning/20 stroke-warning"
            />
            <path d=symbol stroke-width=if parallel { "3" } else { "2" } class="stroke-base-content"/>
            <text text-anchor=anchor font-size="10" font-style="italic" class="fill-base-content/80">
                {lines
                    .into_iter()
                    .enumerate()
                    .map(|(n, line)| {
                        view! { <tspan x=label_x y=label_bottom - (line_count - 1 - n) as f64 * 12.0>{line}</tspan> }
                    })
                    .collect_view()}
            </text>
        </g>
    }
}

const DATA_W: f64 = 14.0;
const DATA_H: f64 = 18.0;

/// Input oder Output als Datenobjekt (Blatt mit Eselsohr, linke obere Ecke `x`, `y`), verbunden
/// durch eine gepunktete Datenassoziation `link` mit der Aufgabe.
#[component]
fn DataObject(text: String, x: f64, y: f64, link: String, input: bool, label_max: usize) -> impl IntoView {
    (!text.is_empty()).then(|| {
        let fold = 5.0;
        let page = format!(
            "M {x} {y} h {} l {fold} {fold} v {} h -{DATA_W} z M {} {y} v {fold} h {fold}",
            DATA_W - fold,
            DATA_H - fold,
            x + DATA_W - fold
        );
        view! {
            <g>
                <title>{format!("{}: {text}", if input { "Input" } else { "Output" })}</title>
                <path d=link fill="none" stroke-width="1" stroke-dasharray="2 2" class="stroke-base-content/60"/>
                <path d=page stroke-width="1" class="fill-base-100 stroke-base-content/70"/>
                <text x=x + DATA_W + 5.0 y=y + DATA_H / 2.0 + 3.0 font-size="10" class="fill-base-content/70">
                    {truncate(&text, label_max)}
                </text>
            </g>
        }
    })
}

fn lane_name(step: &ProcessStep) -> String {
    if step.role.trim().is_empty() {
        NO_ROLE.to_string()
    } else {
        step.role.trim().to_string()
    }
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max - 1).collect::<String>())
    }
}

/// Bricht Text an Wortgrenzen um; was nicht in `max_lines` passt, wird gekürzt.
fn wrap(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let needed = if current.is_empty() { 0 } else { 1 } + word.chars().count();
        if !current.is_empty() && current.chars().count() + needed > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.len() > max_lines {
        let rest = lines[max_lines - 1..].join(" ");
        lines.truncate(max_lines - 1);
        lines.push(rest);
    }
    lines.into_iter().map(|line| truncate(&line, width)).collect()
}
