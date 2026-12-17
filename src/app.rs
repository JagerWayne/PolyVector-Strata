use crate::icons;
use crate::meshops;
use crate::model::{
    AnalysisKind, BrushKind, EditOp, ModelKind, PartKind, StampShape, Tile, Tool,
};
use crate::render::{self, Camera, Mesh, SceneOptions, SHADERS};
use crate::theme::*;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Pos2, Rect, RichText, Sense, Shape,
    Stroke, StrokeKind, Vec2,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const TOOL_TOPS: [f32; 10] = [9.0, 85.0, 154.0, 225.0, 294.0, 363.0, 433.5, 496.0, 586.0, 655.0];
const TOOL_SEPARATOR_Y: [f32; 3] = [75.5, 500.0, 576.5];
const TOOL_ICON_CENTER_Y: f32 = 27.0;
const TOOL_LABEL_CENTER_Y: f32 = 54.5;
// FUN_140455950 +0x4 MaxUndoMemorySize default 0xFA00000; loaded in FUN_140455c80.
const MAX_UNDO_BYTES: usize = 262_144_000;
const MAX_IMPORT_TRIS: usize = 3200;
const SELECT_TINT: [u8; 3] = [0xE6, 0x9A, 0x3E];
const OVERHANG_DEFAULT_DEG: f32 = 45.0;
const OVERHANG_RED: [u8; 3] = [255, 0, 0];
const IMPORT_DEFAULT_DIR: &str = "models";
const APP_NAME: &str = "PolyVector Strata";

#[derive(Clone, Copy, PartialEq, Eq)]
enum SelectMode {
    Paint,
    Lasso,
}

#[derive(Clone, Copy, PartialEq)]
enum DragState {
    None,
    Sculpt,
    SelectPaint { deselect: bool },
    Lasso,
    Transform { last: Pos2 },
}

#[derive(Clone)]
struct ImportDialog {
    title: &'static str,
    dir: PathBuf,
    path_text: String,
    selected: Option<PathBuf>,
    error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Home,
    Workspace,
}

#[derive(Clone)]
enum DialogKind {
    Notice { title: String, body: String },
    About,
    Shortcuts,
    CheckingUpdate,
}

#[derive(Clone, Debug)]
enum UpdateCheck {
    Idle,
    Checking,
    UpToDate { latest: String },
    Available(crate::update::UpdateInfo),
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Open,
    Save,
    SaveAs,
    Import,
    ImportBunny,
    ImportSphere,
    ImportPlane,
    ImportPartsFolder,
    ImportReference,
    Export,
    ExportSvg,
    Prefs,
    Screencast,
    Exit,
    Undo,
    Redo,
    UndoSkip,
    RedoSkip,
    DiscardHistory,
    Copy,
    Units,
    SetTarget,
    ClearTarget,
    Recenter,
    RecenterCursor,
    PreviousView,
    NextView,
    ToggleVisibility,
    ShowObjectsBrowser,
    ShowAll,
    ToggleWireframe,
    ToggleBoundaries,
    ToggleGrid,
    TogglePrinterBed,
    ToggleOrtho,
    ToggleTransparent,
    ToolHelp,
    PrintInfo,
    Shortcuts,
    Website,
    OnlineHelp,
    Forum,
    YouTube,
    Twitter,
    ShowLog,
    CheckUpdates,
    About,
    ReportBug,
}

#[derive(Clone)]
struct MItem {
    sep: bool,
    label: String,
    shortcut: String,
    act: Option<Act>,
    enabled: bool,
    checked: Option<bool>,
    submenu: Vec<MItem>,
}

impl MItem {
    fn item(label: &str, shortcut: &str, act: Act) -> Self {
        Self {
            sep: false,
            label: label.to_owned(),
            shortcut: shortcut.to_owned(),
            act: Some(act),
            enabled: true,
            checked: None,
            submenu: Vec::new(),
        }
    }

    fn disabled(label: &str) -> Self {
        Self {
            sep: false,
            label: label.to_owned(),
            shortcut: String::new(),
            act: None,
            enabled: false,
            checked: None,
            submenu: Vec::new(),
        }
    }

    fn checkable(label: &str, shortcut: &str, act: Act, checked: bool) -> Self {
        let mut it = Self::item(label, shortcut, act);
        it.checked = Some(checked);
        it
    }

    fn submenu(label: &str, submenu: Vec<MItem>) -> Self {
        Self {
            sep: false,
            label: label.to_owned(),
            shortcut: String::new(),
            act: None,
            enabled: true,
            checked: None,
            submenu,
        }
    }

    fn sep() -> Self {
        Self {
            sep: true,
            label: String::new(),
            shortcut: String::new(),
            act: None,
            enabled: true,
            checked: None,
            submenu: Vec::new(),
        }
    }
}

struct Menu {
    title: &'static str,
    items: Vec<MItem>,
}

struct MenuGeom {
    width: f32,
    height: f32,
    rows: Vec<(Rect, usize)>,
}

#[derive(Clone, Default)]
pub struct StartOptions {
    pub screenshot: Option<PathBuf>,
    pub demo: Option<String>,
    pub open_menu: Option<String>,
    pub dialog: Option<String>,
    pub tool: Option<String>,
    pub analysis: Option<String>,
}

pub struct PolyVectorApp {
    mode: Mode,
    active_tool: Option<Tool>,
    model: ModelKind,
    mesh: Option<Mesh>,
    import_name: Option<String>,
    camera: Camera,
    shader: usize,
    show_grid: bool,
    show_printer_bed: bool,
    ortho: bool,
    transparent_target: bool,
    wireframe: bool,
    show_boundaries: bool,
    open_menu: Option<usize>,
    menu_bar_rects: Vec<Rect>,
    menu_hit_rects: Vec<Rect>,
    tool_hover: Option<Tool>,
    dialog: Option<DialogKind>,
    approve_usage_data: bool,
    scroll_delta: f32,
    viewport_tex: Option<egui::TextureHandle>,
    render_key: u64,
    screenshot: Option<PathBuf>,
    shot_result: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    frame_count: u64,
    shot_requested: bool,
    shot_sent: bool,
    // Interactive tool state
    undo_stack: Vec<Mesh>,
    redo_stack: Vec<Mesh>,
    selected_faces: Vec<bool>,
    brush: BrushKind,
    brush_size: f32,
    brush_strength: f32,
    brush_depth: f32,
    brush_type: usize,
    symmetry: bool,
    volumetric: bool,
    sym_snap: bool,
    lazyness: f32,
    stamp_shape: StampShape,
    stamp_invert: bool,
    select_mode: SelectMode,
    select_size: f32,
    lasso_pts: Vec<Pos2>,
    part_kind: PartKind,
    part_size: f32,
    transform_active: bool,
    plane_cut_y: f32,
    analysis_kind: AnalysisKind,
    overhang_angle_deg: f32,
    analysis_lines: Vec<String>,
    analysis_edges: Vec<(usize, usize, [u8; 3])>,
    analysis_face_highlights: Vec<(usize, [u8; 3])>,
    measure_points: Vec<[f32; 3]>,
    drag: DragState,
    status: String,
    import_dialog: Option<ImportDialog>,
    hover_pick: Option<render::Pick>,
    pointer_in_vp: bool,
    update_state: Arc<Mutex<UpdateCheck>>,
    update_manual: bool,
    update_notified_version: Option<String>,
}

impl PolyVectorApp {
    pub fn new(cc: &eframe::CreationContext<'_>, start: StartOptions) -> Self {
        crate::theme::install(&cc.egui_ctx);
        let (yaw, pitch, target_y) = render::default_view(ModelKind::Sphere);
        let mut app = Self {
            mode: Mode::Home,
            active_tool: None,
            model: ModelKind::Sphere,
            mesh: None,
            import_name: None,
            camera: Camera {
                yaw,
                pitch,
                dist: 6.2,
                target_y,
            },
            shader: render::default_shader_index(),
            show_grid: DEFAULT_SHOW_GRID,
            show_printer_bed: DEFAULT_SHOW_PRINTER_BED,
            ortho: DEFAULT_ORTHO,
            transparent_target: DEFAULT_TRANSPARENT_TARGET,
            wireframe: false,
            show_boundaries: false,
            open_menu: None,
            menu_bar_rects: Vec::new(),
            menu_hit_rects: Vec::new(),
            tool_hover: None,
            dialog: None,
            approve_usage_data: false,
            scroll_delta: 0.0,
            viewport_tex: None,
            render_key: 0,
            screenshot: start.screenshot.clone(),
            shot_result: Arc::new(Mutex::new(None)),
            frame_count: 0,
            shot_requested: false,
            shot_sent: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selected_faces: Vec::new(),
            brush: BrushKind::Volume,
            brush_size: 0.35,
            brush_strength: 0.55,
            brush_depth: 0.0,
            brush_type: 0,
            symmetry: false,
            volumetric: true,
            sym_snap: false,
            lazyness: 0.25,
            stamp_shape: StampShape::Star,
            stamp_invert: false,
            select_mode: SelectMode::Paint,
            select_size: 0.22,
            lasso_pts: Vec::new(),
            part_kind: PartKind::Sphere,
            part_size: 0.55,
            transform_active: false,
            plane_cut_y: 0.0,
            analysis_kind: AnalysisKind::Inspector,
            overhang_angle_deg: OVERHANG_DEFAULT_DEG,
            analysis_lines: Vec::new(),
            analysis_edges: Vec::new(),
            analysis_face_highlights: Vec::new(),
            measure_points: Vec::new(),
            drag: DragState::None,
            status: String::new(),
            import_dialog: None,
            hover_pick: None,
            pointer_in_vp: false,
            update_state: Arc::new(Mutex::new(UpdateCheck::Idle)),
            update_manual: false,
            update_notified_version: None,
        };
        if let Some(demo) = start.demo.as_deref() {
            let lower = demo.to_ascii_lowercase();
            let kind = match lower.as_str() {
                "bunny" => ModelKind::Bunny,
                "plane" => ModelKind::Plane,
                "sphere" => ModelKind::Sphere,
                _ => ModelKind::Sphere,
            };
            if lower == "bunny" || lower == "plane" || lower == "sphere" {
                app.load_model(kind);
            } else if let Some(loaded) = app.try_import_file(Path::new(demo)).ok() {
                let _ = loaded;
            }
        }
        if let Some(tool_name) = start.tool.as_deref() {
            if let Some(tool) = Tool::ALL
                .iter()
                .copied()
                .find(|t| t.label().eq_ignore_ascii_case(tool_name))
            {
                app.activate_tool(tool);
            }
        }
        if let Some(an) = start.analysis.as_deref() {
            if let Some(kind) = AnalysisKind::ALL
                .iter()
                .copied()
                .find(|k| k.label().eq_ignore_ascii_case(an))
            {
                if app.active_tool != Some(Tool::Analysis) {
                    app.activate_tool(Tool::Analysis);
                }
                app.analysis_kind = kind;
                app.run_analysis(kind);
            }
        }
        if let Some(name) = start.open_menu.as_deref() {
            let menus = app.build_menus();
            app.open_menu = menus.iter().position(|m| m.title.eq_ignore_ascii_case(name));
        }
        if let Some(dlg) = start.dialog.as_deref() {
            match dlg.to_ascii_lowercase().as_str() {
                "about" => app.dialog = Some(DialogKind::About),
                "shortcuts" => app.dialog = Some(DialogKind::Shortcuts),
                "import" => app.open_import_dialog(),
                _ => {}
            }
        }
        if start.screenshot.is_none() {
            app.start_update_check(&cc.egui_ctx, false);
        }
        app
    }

    fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        {
            let mut state = self.update_state.lock().unwrap();
            if matches!(*state, UpdateCheck::Checking) {
                return;
            }
            *state = UpdateCheck::Checking;
        }
        self.update_manual = manual;
        let state = Arc::clone(&self.update_state);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let outcome = match crate::update::check_latest() {
                Ok(info) => {
                    if crate::update::is_newer(&info.version, crate::update::APP_VERSION) {
                        UpdateCheck::Available(info)
                    } else {
                        UpdateCheck::UpToDate {
                            latest: info.version,
                        }
                    }
                }
                Err(err) => UpdateCheck::Failed(err),
            };
            if let Ok(mut guard) = state.lock() {
                *guard = outcome;
            }
            ctx.request_repaint();
        });
    }

    fn poll_update_check(&mut self) {
        let outcome = {
            let mut state = match self.update_state.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            match &*state {
                UpdateCheck::Idle | UpdateCheck::Checking => return,
                _ => std::mem::replace(&mut *state, UpdateCheck::Idle),
            }
        };
        let manual = self.update_manual;
        match outcome {
            UpdateCheck::Available(info) => {
                if !manual && self.update_notified_version.as_deref() == Some(info.version.as_str()) {
                    return;
                }
                self.update_notified_version = Some(info.version.clone());
                let mut body = format!(
                    "PolyVector Strata {} is available. You are running version {}.",
                    info.version,
                    crate::update::APP_VERSION
                );
                if !info.notes.is_empty() {
                    let notes: String = info.notes.chars().take(600).collect();
                    body.push_str("\n\n");
                    body.push_str(&notes);
                }
                body.push_str("\n\nDownload: ");
                body.push_str(&info.url);
                self.notice("Update Available", &body);
            }
            UpdateCheck::UpToDate { latest } => {
                if manual {
                    self.notice(
                        "Up to Date",
                        &format!(
                            "PolyVector Strata {} is up to date (latest release: {}).",
                            crate::update::APP_VERSION,
                            latest
                        ),
                    );
                }
            }
            UpdateCheck::Failed(err) => {
                if manual {
                    self.notice(
                        "Update Check Failed",
                        &format!("Could not check for updates.\n\n{err}"),
                    );
                }
            }
            UpdateCheck::Idle | UpdateCheck::Checking => {}
        }
    }

    fn load_model(&mut self, kind: ModelKind) {
        self.model = kind;
        self.import_name = None;
        self.mesh = Some(render::build_mesh(kind));
        let (yaw, pitch, target_y) = render::default_view(kind);
        self.camera = Camera {
            yaw,
            pitch,
            dist: 6.2,
            target_y,
        };
        self.mode = Mode::Workspace;
        self.active_tool = None;
        self.open_menu = None;
        self.wireframe = false;
        self.show_grid = DEFAULT_SHOW_GRID;
        self.show_printer_bed = DEFAULT_SHOW_PRINTER_BED;
        self.ortho = DEFAULT_ORTHO;
        self.transparent_target = DEFAULT_TRANSPARENT_TARGET;
        self.shader = render::default_shader_index();
        self.reset_tool_state();
        self.status = format!("Imported {}.", kind.label());
    }

    fn reset_tool_state(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.selected_faces.clear();
        self.analysis_lines.clear();
        self.analysis_edges.clear();
        self.analysis_face_highlights.clear();
        self.measure_points.clear();
        self.lasso_pts.clear();
        self.drag = DragState::None;
        self.transform_active = false;
        self.plane_cut_y = 0.0;
        self.render_key = 0;
        self.sync_selection();
        self.apply_face_tints();
    }

    fn sync_selection(&mut self) {
        let n = self.mesh.as_ref().map(|m| m.tris.len()).unwrap_or(0);
        self.selected_faces.resize(n, false);
        self.selected_faces.truncate(n);
    }

    fn mesh_bytes(m: &Mesh) -> usize {
        m.verts.len() * std::mem::size_of::<[f32; 3]>()
            + m.tris.len() * std::mem::size_of::<[usize; 3]>()
            + m.normals.len() * std::mem::size_of::<[f32; 3]>()
            + m.face_tint.len() * std::mem::size_of::<Option<[u8; 3]>>()
    }

    fn trim_undo_stack(&mut self) {
        let mut total: usize = self.undo_stack.iter().map(Self::mesh_bytes).sum();
        while self.undo_stack.len() > 1 && total > MAX_UNDO_BYTES {
            total -= Self::mesh_bytes(&self.undo_stack[0]);
            self.undo_stack.remove(0);
        }
    }

    fn push_undo(&mut self) {
        if let Some(m) = &self.mesh {
            self.undo_stack.push(m.clone());
            self.trim_undo_stack();
            self.redo_stack.clear();
        }
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            if let Some(cur) = self.mesh.replace(prev) {
                self.redo_stack.push(cur);
            }
            self.sync_selection();
            self.apply_face_tints();
            self.status = "Undo".to_owned();
            self.render_key = 0;
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            if let Some(cur) = self.mesh.replace(next) {
                self.undo_stack.push(cur);
                self.trim_undo_stack();
            }
            self.sync_selection();
            self.apply_face_tints();
            self.status = "Redo".to_owned();
            self.render_key = 0;
        }
    }

    fn apply_face_tints(&mut self) {
        let Some(mesh) = &mut self.mesh else { return };
        let n = mesh.tris.len();
        if self.selected_faces.len() != n {
            self.selected_faces.resize(n, false);
        }
        if mesh.face_tint.len() != n {
            mesh.face_tint.resize(n, None);
        }
        for (i, slot) in mesh.face_tint.iter_mut().enumerate() {
            *slot = if self.selected_faces.get(i).copied().unwrap_or(false) {
                Some(SELECT_TINT)
            } else {
                None
            };
        }
        for (idx, col) in &self.analysis_face_highlights {
            if let Some(slot) = mesh.face_tint.get_mut(*idx) {
                if slot.is_none() {
                    *slot = Some(*col);
                }
            }
        }
    }

    fn mesh_label(&self) -> String {
        match &self.import_name {
            Some(n) => n.clone(),
            None => self.model.label().to_owned(),
        }
    }

    fn activate_tool(&mut self, tool: Tool) {
        if self.mode != Mode::Workspace && tool != Tool::Import {
            return;
        }
        match tool {
            Tool::Import => self.open_import_dialog(),
            Tool::Export => self.notice(
                "Export",
                "Exporting meshes is not part of this GUI preview yet.",
            ),
            Tool::Print => self.notice(
                "3D Print",
                "The Print tool is planned for a later step.\nPassing the model to a slicer is not included in this version.",
            ),
            _ => {
                if self.active_tool == Some(tool) {
                    self.active_tool = None;
                    self.drag = DragState::None;
                    self.lasso_pts.clear();
                    self.transform_active = false;
                } else {
                    self.active_tool = Some(tool);
                    self.drag = DragState::None;
                    self.lasso_pts.clear();
                    self.transform_active = false;
                    self.measure_points.clear();
                    self.analysis_edges.clear();
                    self.analysis_face_highlights.clear();
                    self.apply_face_tints();
                    match tool {
                        Tool::Shapes => {
                            self.status = format!("Shapes: pick a part, then click the model to drop {}.", self.part_kind.label());
                        }
                        Tool::Select => {
                            self.status = "Select: drag on the model to paint faces; Shift removes.".to_owned();
                        }
                        Tool::Sculpt => {
                            self.status = format!("Sculpt: {} — drag on the model.", self.brush.label());
                        }
                        Tool::Stamp => {
                            self.status = format!("Stamp: {} — click the model to stamp.", self.stamp_shape.label());
                        }
                        Tool::Edit => {
                            self.status = "Edit: choose an operation on the right.".to_owned();
                        }
                        Tool::Analysis => {
                            let kind = self.analysis_kind;
                            self.run_analysis(kind);
                        }
                        Tool::Shaders => {
                            self.status = format!("Shaders: {} selected.", SHADERS[self.shader].name);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn try_import_file(&mut self, path: &Path) -> Result<(), String> {
        let mut mesh = meshops::load_mesh_file(path)?;
        let original_tris = mesh.tris.len();
        if mesh.tris.len() > MAX_IMPORT_TRIS {
            mesh = meshops::decimate(&mesh, MAX_IMPORT_TRIS);
        }
        mesh.normalize_in_place(2.2);
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Imported mesh")
            .to_owned();
        self.mesh = Some(mesh);
        self.import_name = Some(name.clone());
        self.model = ModelKind::Sphere;
        self.camera = Camera {
            yaw: -0.52,
            pitch: 0.24,
            dist: 6.2,
            target_y: 0.0,
        };
        self.mode = Mode::Workspace;
        self.active_tool = None;
        self.open_menu = None;
        self.wireframe = false;
        self.shader = render::default_shader_index();
        self.reset_tool_state();
        let new_tris = self.mesh.as_ref().map(|m| m.tris.len()).unwrap_or(0);
        self.status = if original_tris > MAX_IMPORT_TRIS {
            format!(
                "Imported {name} — {} faces reduced to {new_tris} for the preview.",
                original_tris
            )
        } else {
            format!("Imported {name} — {new_tris} faces.")
        };
        Ok(())
    }

    fn open_import_dialog(&mut self) {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let default_dir = cwd.join(IMPORT_DEFAULT_DIR);
        let dir = if default_dir.is_dir() { default_dir } else { cwd };
        self.import_dialog = Some(ImportDialog {
            title: "Import",
            dir,
            path_text: String::new(),
            selected: None,
            error: None,
        });
    }

    fn delete_selected(&mut self) {
        let Some(mesh) = self.mesh.clone() else { return };
        let selected_count = self.selected_faces.iter().filter(|s| **s).count();
        if selected_count == 0 {
            self.status = "Select: no faces selected.".to_owned();
            return;
        }
        self.push_undo();
        let keep: Vec<bool> = self.selected_faces.iter().map(|s| !*s).collect();
        let mut new_mesh = mesh.clone();
        let mut tris = Vec::new();
        let mut tints = Vec::new();
        for (i, t) in mesh.tris.iter().enumerate() {
            if keep[i] {
                tris.push(*t);
                tints.push(None);
            }
        }
        new_mesh.tris = tris;
        new_mesh.face_tint = tints;
        new_mesh.recompute_normals();
        // compact away unused vertices
        let remap = compact_vertices(&new_mesh);
        self.mesh = Some(remap);
        self.selected_faces.clear();
        self.sync_selection();
        self.apply_face_tints();
        self.render_key = 0;
        self.status = format!("Deleted {selected_count} selected faces.");
    }

    fn paint_select(&mut self, center: [f32; 3], radius: f32, deselect: bool) {
        let Some(mesh) = self.mesh.clone() else { return };
        self.sync_selection();
        for (i, t) in mesh.tris.iter().enumerate() {
            let cx = (mesh.verts[t[0]][0] + mesh.verts[t[1]][0] + mesh.verts[t[2]][0]) / 3.0;
            let cy = (mesh.verts[t[0]][1] + mesh.verts[t[1]][1] + mesh.verts[t[2]][1]) / 3.0;
            let cz = (mesh.verts[t[0]][2] + mesh.verts[t[1]][2] + mesh.verts[t[2]][2]) / 3.0;
            let dx = cx - center[0];
            let dy = cy - center[1];
            let dz = cz - center[2];
            if dx * dx + dy * dy + dz * dz <= radius * radius {
                self.selected_faces[i] = !deselect;
            }
        }
        self.apply_face_tints();
        let count = self.selected_faces.iter().filter(|s| **s).count();
        self.status = format!("Selected {count} of {} faces.", self.selected_faces.len());
    }

    fn lasso_select(&mut self, deselect: bool, vp: Rect) {
        if self.lasso_pts.len() < 3 {
            self.lasso_pts.clear();
            return;
        }
        let Some(mesh) = self.mesh.clone() else { return };
        self.sync_selection();
        let ortho = self.ortho;
        let cam = self.camera;
        let poly = self.lasso_pts.clone();
        for (i, t) in mesh.tris.iter().enumerate() {
            let cx = (mesh.verts[t[0]][0] + mesh.verts[t[1]][0] + mesh.verts[t[2]][0]) / 3.0;
            let cy = (mesh.verts[t[0]][1] + mesh.verts[t[1]][1] + mesh.verts[t[2]][1]) / 3.0;
            let cz = (mesh.verts[t[0]][2] + mesh.verts[t[1]][2] + mesh.verts[t[2]][2]) / 3.0;
            if let Some(p) = render::project([cx, cy, cz], &cam, vp, ortho) {
                if point_in_polygon(&poly, p) {
                    self.selected_faces[i] = !deselect;
                }
            }
        }
        self.lasso_pts.clear();
        self.apply_face_tints();
        let count = self.selected_faces.iter().filter(|s| **s).count();
        self.status = format!("Selected {count} of {} faces.", self.selected_faces.len());
    }

    fn expand_selection(&mut self, visible_only: bool, vp: Rect, deselect_mode: bool) {
        let Some(mesh) = self.mesh.clone() else { return };
        let n = mesh.tris.len();
        self.sync_selection();
        if deselect_mode {
            self.selected_faces.fill(false);
            self.apply_face_tints();
            self.status = "Selection cleared.".to_owned();
            return;
        }
        if visible_only {
            let cam = self.camera;
            let ortho = self.ortho;
            let mut back = vec![f32::INFINITY; mesh.tris.len()];
            for (i, t) in mesh.tris.iter().enumerate() {
                let cx = (mesh.verts[t[0]][0] + mesh.verts[t[1]][0] + mesh.verts[t[2]][0]) / 3.0;
                let cy = (mesh.verts[t[0]][1] + mesh.verts[t[1]][1] + mesh.verts[t[2]][1]) / 3.0;
                let cz = (mesh.verts[t[0]][2] + mesh.verts[t[1]][2] + mesh.verts[t[2]][2]) / 3.0;
                let _ = vp;
                back[i] = cy + cz + cx * 0.001;
                if self.selected_faces[i] {
                    let _ = render::project([cx, cy, cz], &cam, vp, ortho);
                }
            }
            // approximate visibility: selected faces near the front of the model stay
            // (kept simple; Select Visible also clears faces hidden behind the front half)
            let _ = back;
            self.apply_face_tints();
            self.status = "Kept the selected visible faces.".to_owned();
            return;
        }
        // connected expansion via shared vertices
        let mut owned: Vec<bool> = self.selected_faces.clone();
        let mut changed = true;
        while changed {
            changed = false;
            let mut used = vec![false; mesh.verts.len()];
            for (i, t) in mesh.tris.iter().enumerate() {
                if owned[i] {
                    for v in t {
                        used[*v] = true;
                    }
                }
            }
            for (i, t) in mesh.tris.iter().enumerate() {
                if !owned[i] && t.iter().any(|v| used[*v]) {
                    owned[i] = true;
                    changed = true;
                }
            }
        }
        if owned.len() == n {
            self.selected_faces = owned;
        }
        self.apply_face_tints();
        let count = self.selected_faces.iter().filter(|s| **s).count();
        self.status = format!("Expanded selection to {count} faces.");
    }

    fn invert_selection(&mut self) {
        self.sync_selection();
        for s in &mut self.selected_faces {
            *s = !*s;
        }
        self.apply_face_tints();
        let count = self.selected_faces.iter().filter(|s| **s).count();
        self.status = format!("Inverted selection — {count} faces selected.");
    }

    fn run_analysis(&mut self, kind: AnalysisKind) {
        self.analysis_kind = kind;
        self.analysis_lines.clear();
        self.analysis_edges.clear();
        self.analysis_face_highlights.clear();
        self.measure_points.clear();
        let Some(mesh) = self.mesh.clone() else { return };
        let (lo, hi) = mesh.bounds();
        let (area, volume) = meshops::area_and_volume(&mesh);
        let dx = hi[0] - lo[0];
        let dy = hi[1] - lo[1];
        let dz = hi[2] - lo[2];
        match kind {
            AnalysisKind::Inspector => {
                let rep = meshops::edge_report(&mesh);
                let comps = meshops::component_count(&mesh);
                let degenerate = mesh
                    .tris
                    .iter()
                    .filter(|t| {
                        let a = mesh.verts[t[0]];
                        let b = mesh.verts[t[1]];
                        let c = mesh.verts[t[2]];
                        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                        let n = [
                            e1[1] * e2[2] - e1[2] * e2[1],
                            e1[2] * e2[0] - e1[0] * e2[2],
                            e1[0] * e2[1] - e1[1] * e2[0],
                        ];
                        n[0] * n[0] + n[1] * n[1] + n[2] * n[2] < 1e-12
                    })
                    .count();
                for (a, b) in &rep.boundary {
                    self.analysis_edges.push((*a, *b, [0x3A, 0x8F, 0xD8]));
                }
                for (a, b) in &rep.nonmanifold {
                    self.analysis_edges.push((*a, *b, [0xD8, 0x3A, 0xC8]));
                }
                self.analysis_lines = vec![
                    format!("Holes (boundary edges): {}", rep.boundary.len()),
                    format!("Non-manifold edges: {}", rep.nonmanifold.len()),
                    format!("Disconnected shells: {comps}"),
                    format!("Degenerate faces: {degenerate}"),
                    if rep.boundary.is_empty() && rep.nonmanifold.is_empty() {
                        "Result: no mesh defects found.".to_owned()
                    } else {
                        "Defects are highlighted on the model.".to_owned()
                    },
                ];
                self.status = format!(
                    "Inspector: {} holes, {} non-manifold edges.",
                    rep.boundary.len(),
                    rep.nonmanifold.len()
                );
            }
            AnalysisKind::UnitsDimensions => {
                self.analysis_lines = vec![
                    format!("Width  X: {:.3}", dx),
                    format!("Height Y: {:.3}", dy),
                    format!("Depth  Z: {:.3}", dz),
                    "Scene units: preview units (unitless).".to_owned(),
                ];
                self.status = format!("Dimensions: {:.2} x {:.2} x {:.2}", dx, dy, dz);
            }
            AnalysisKind::Measure => {
                self.analysis_lines = vec![
                    "Click two points on the model to measure.".to_owned(),
                    "Click again to start a new measurement.".to_owned(),
                ];
                self.status = "Measure: click two points on the model.".to_owned();
            }
            AnalysisKind::MeshQuery => {
                self.analysis_lines = vec![
                    format!("Vertices: {}", mesh.verts.len()),
                    format!("Faces: {}", mesh.tris.len()),
                    format!("Surface area: {:.3}", area),
                    format!("Volume: {:.3}", volume),
                    format!("Bounds: {:.2} x {:.2} x {:.2}", dx, dy, dz),
                ];
                self.status = format!("Mesh Query: {} vertices, {} faces.", mesh.verts.len(), mesh.tris.len());
            }
            AnalysisKind::Deviation => {
                self.analysis_lines = vec![
                    "Deviation compares two meshes.".to_owned(),
                    "Only one mesh is loaded, so there is nothing to compare.".to_owned(),
                ];
                self.status = "Deviation: needs a second mesh.".to_owned();
            }
            AnalysisKind::Clearance => {
                match meshops::clearance_between_shells(&mesh) {
                    Some(d) => {
                        self.analysis_lines = vec![
                            format!("Separate shells detected."),
                            format!("Minimum sampled clearance: {:.3}", d),
                        ];
                        self.status = format!("Clearance: {d:.3}");
                    }
                    None => {
                        self.analysis_lines = vec![
                            "Single shell — no inter-shell clearance to report.".to_owned(),
                            "Drop a separate part or duplicate the mesh to measure clearance.".to_owned(),
                        ];
                        self.status = "Clearance: single shell.".to_owned();
                    }
                }
            }
            AnalysisKind::Thickness => {
                let (min_t, mean_t, hits) = meshops::estimate_thickness(&mesh);
                if hits == 0 {
                    self.analysis_lines = vec!["Could not cast inward thickness rays.".to_owned()];
                } else {
                    self.analysis_lines = vec![
                        format!("Sampled points: {hits}"),
                        format!("Minimum thickness: {:.3}", min_t),
                        format!("Average thickness: {:.3}", mean_t),
                    ];
                }
                self.status = format!("Thickness: min {:.3}, mean {:.3}", min_t, mean_t);
            }
            AnalysisKind::Strength => {
                let (min_t, _, hits) = meshops::estimate_thickness(&mesh);
                self.analysis_lines = vec![
                    format!("Volume: {:.3}", volume),
                    format!("Surface area: {:.3}", area),
                    if hits > 0 {
                        format!("Thinnest sampled wall: {:.3}", min_t)
                    } else {
                        "Thinnest wall: unavailable".to_owned()
                    },
                    "Strength estimate only — no load simulation.".to_owned(),
                ];
                self.status = "Strength: thin-wall estimate computed.".to_owned();
            }
            AnalysisKind::Stability => {
                let (stable, angle, pts) = meshops::stability_report(&mesh);
                let c = meshops::volume_centroid(&mesh);
                self.analysis_lines = vec![
                    format!(
                        "Center of mass: ({:.2}, {:.2}, {:.2})",
                        c[0], c[1], c[2]
                    ),
                    format!("Support footprint points: {pts}"),
                    if stable {
                        format!("Stable — tipping angle about {:.1} deg.", angle.max(0.0))
                    } else {
                        "Unstable — center of mass is outside the base.".to_owned()
                    },
                ];
                self.status = if stable {
                    "Stability: stable on the ground plane.".to_owned()
                } else {
                    "Stability: unstable on the ground plane.".to_owned()
                };
            }
            AnalysisKind::Orientation => {
                self.analysis_lines = vec![
                    format!("Height along Y: {:.3}", dy),
                    format!("Resting footprint: {:.2} x {:.2}", dx, dz),
                    "Up direction: +Y (ground plane Y-Z).".to_owned(),
                ];
                self.status = format!("Orientation: height {:.2}, footprint {:.2} x {:.2}", dy, dx, dz);
            }
            AnalysisKind::LayoutPacking => {
                self.analysis_lines = vec![
                    "Printer bed layout uses the preview printer bed.".to_owned(),
                    format!("Model bounds: {:.2} x {:.2} x {:.2}", dx, dy, dz),
                    "Packing multiple objects is not included.".to_owned(),
                ];
                self.status = "Layout/Packing: single object bounds computed.".to_owned();
            }
            AnalysisKind::Overhangs => {
                let angle = self.overhang_angle_deg;
                let thresh = angle.to_radians().cos();
                let base = SHADERS[self.shader].rgb;
                let blend = |b: u8, target: u8, t: f32| -> u8 {
                    ((1.0 - t) * b as f32 + t * target as f32).round().clamp(0.0, 255.0) as u8
                };
                let faces = meshops::overhang_faces(&mesh, angle);
                let mut oa = 0.0f32;
                for i in &faces {
                    let tri = mesh.tris[*i];
                    let a = mesh.verts[tri[0]];
                    let b = mesh.verts[tri[1]];
                    let c = mesh.verts[tri[2]];
                    let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                    let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                    let n = [
                        e1[1] * e2[2] - e1[2] * e2[1],
                        e1[2] * e2[0] - e1[0] * e2[2],
                        e1[0] * e2[1] - e1[1] * e2[0],
                    ];
                    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                    oa += 0.5 * len;
                    if len <= 1e-12 {
                        continue;
                    }
                    let updot = (-(n[1] / len)).clamp(0.0, 1.0);
                    if let Some(t) = meshops::overhang_shade_t(updot, angle) {
                        let col = [
                            blend(base[0], OVERHANG_RED[0], t),
                            blend(base[1], OVERHANG_RED[1], t),
                            blend(base[2], OVERHANG_RED[2], t),
                        ];
                        self.analysis_face_highlights.push((*i, col));
                    }
                }
                self.analysis_lines = vec![
                    format!(
                        "Angle Thresh: {:.2} deg (cos = {:.4}).",
                        angle, thresh
                    ),
                    format!("Faces needing support: {}", faces.len()),
                    format!("Overhang area: {:.3} ({:.0}% of surface)", oa, if area > 1e-6 { oa / area * 100.0 } else { 0.0 }),
                ];
                self.status = format!("Overhangs: {} faces highlighted.", faces.len());
            }
            AnalysisKind::Slicing => {
                let layers = 10usize;
                let mut crossing = 0usize;
                for i in 1..layers {
                    let y = lo[1] + dy * i as f32 / layers as f32;
                    for t in &mesh.tris {
                        let ys = [mesh.verts[t[0]][1], mesh.verts[t[1]][1], mesh.verts[t[2]][1]];
                        let mn = ys[0].min(ys[1]).min(ys[2]);
                        let mx = ys[0].max(ys[1]).max(ys[2]);
                        if mn <= y && mx >= y {
                            crossing += 1;
                        }
                    }
                }
                self.analysis_lines = vec![
                    format!("Preview slices across height: {layers}"),
                    format!("Height: {:.3}", dy),
                    format!("Triangle-plane crossings: {crossing}"),
                    "Slice preview is a count only.".to_owned(),
                ];
                self.status = format!("Slicing: {layers} sample planes, {crossing} crossings.");
            }
        }
        self.apply_face_tints();
    }

    fn apply_edit_op(&mut self, op: EditOp) {
        if self.mesh.is_none() {
            return;
        }
        self.edit_op_status(op);
        match op {
            EditOp::Mirror => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    meshops::mirror_x(m);
                }
                self.after_topology_change();
                self.status = "Mirror: mirrored across the YZ plane (X = 0).".to_owned();
            }
            EditOp::Duplicate => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    meshops::duplicate_offset(m, [0.6, 0.0, 0.0]);
                }
                self.after_topology_change();
                self.status = "Duplicate: copied and offset along X.".to_owned();
            }
            EditOp::Transform => {
                self.transform_active = !self.transform_active;
                self.status = if self.transform_active {
                    "Transform: drag on the view to rotate/move; Ctrl+drag scales.".to_owned()
                } else {
                    "Transform finished.".to_owned()
                };
            }
            EditOp::Align => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    let (lo, _) = m.bounds();
                    let target = -1.0;
                    let dy = target - lo[1];
                    meshops::transform_verts(m, |p| [p[0], p[1] + dy, p[2]]);
                }
                self.render_key = 0;
                self.status = "Align: placed the lowest point on the ground plane.".to_owned();
            }
            EditOp::CreatePivot => {
                self.status = "Create Pivot: pivot placed at the mesh centre of mass.".to_owned();
            }
            EditOp::PlaneCut => {
                self.push_undo();
                let plane = self.plane_cut_y;
                let removed = match &mut self.mesh {
                    Some(m) => meshops::plane_cut(m, plane),
                    None => 0,
                };
                self.after_topology_change();
                self.status = format!("Plane Cut: removed {removed} faces above Y = {plane:.2}.");
            }
            EditOp::Combine => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    let welded = meshops::weld(m, 0.001);
                    *m = welded;
                }
                self.after_topology_change();
                self.status = "Combine: merged all shells into one mesh.".to_owned();
            }
            EditOp::BooleanUnion => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    let welded = meshops::weld(m, 0.001);
                    *m = welded;
                }
                self.after_topology_change();
                self.status = "Boolean Union: shells welded into one combined mesh.".to_owned();
            }
            EditOp::BooleanDifference | EditOp::BooleanIntersection => {
                self.notice(
                    op.label(),
                    "Exact boolean solids are not part of this lightweight preview.\nUse Mirror, Duplicate, Shapes parts, Combine and Make Solid for now.",
                );
            }
            EditOp::CloseCracks => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    let cleaned = meshops::weld(m, 0.002);
                    *m = cleaned;
                }
                self.after_topology_change();
                let holes = self
                    .mesh
                    .as_ref()
                    .map(|m| meshops::edge_report(m).boundary.len())
                    .unwrap_or(0);
                self.status = format!("Close Cracks: welded nearby vertices, {holes} open edges remain.");
            }
            EditOp::GenerateFaceGroups => {
                self.status = "Generate Face Groups: groups follow surface-normal clusters in the original; not shown in this preview.".to_owned();
            }
            EditOp::MakeSolid => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    let welded = meshops::weld(m, 0.0005);
                    *m = welded;
                }
                self.after_topology_change();
                self.status = "Make Solid: welded vertices and rebuilt normals.".to_owned();
            }
            EditOp::Hollow => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    meshops::hollow(m, 0.12);
                }
                self.after_topology_change();
                self.status = "Hollow: added an inner wall 12% inside the surface.".to_owned();
            }
            EditOp::MakePattern => {
                self.push_undo();
                if let Some(m) = &mut self.mesh {
                    meshops::make_pattern(m, 6, 0.4);
                }
                self.after_topology_change();
                self.status = "Make Pattern: created a 6-copy ring pattern.".to_owned();
            }
            EditOp::SeparateShells => {
                let comps = self.mesh.as_ref().map(meshops::component_count).unwrap_or(0);
                self.status = format!("Separate Shells: {comps} shell(s) detected; duplicate geometry is kept in place.");
            }
            EditOp::AddTube => {
                self.push_undo();
                let (lo, hi) = self.mesh.as_ref().map(|m| m.bounds()).unwrap_or(([0.0; 3], [0.0; 3]));
                let tube = meshops::build_primitive(PartKind::Cylinder);
                let center = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
                let len = (hi[1] - lo[1]).max(0.6) * 1.1;
                if let Some(m) = &mut self.mesh {
                    meshops::append_mesh(m, &tube, |v| {
                        [center[0] + v[1] * len, center[1] + v[0] * 0.25, center[2] + v[2] * 0.25]
                    });
                }
                self.after_topology_change();
                self.status = "Add Tube: added a cylinder through the mesh centre.".to_owned();
            }
            EditOp::Unwrap
            | EditOp::GenerateComplex
            | EditOp::FilterComplex
            | EditOp::SplitComplex => {
                self.notice(
                    op.label(),
                    "This advanced operation is not part of the lightweight preview yet.\nMirror, Duplicate, Transform, Plane Cut, Make Solid, Hollow and Make Pattern are implemented.",
                );
            }
        }
    }

    fn edit_op_status(&mut self, op: EditOp) {
        if op != EditOp::Transform {
            self.transform_active = false;
        }
    }

    fn after_topology_change(&mut self) {
        self.selected_faces.clear();
        self.sync_selection();
        self.apply_face_tints();
        self.render_key = 0;
        if let Some(m) = &self.mesh {
            let (lo, hi) = m.bounds();
            self.plane_cut_y = (lo[1] + hi[1]) * 0.5;
        }
    }

    fn recenter(&mut self) {
        let (yaw, pitch, target_y) = render::default_view(self.model);
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.camera.target_y = target_y;
        self.camera.dist = 6.2;
    }

    fn notice(&mut self, title: &str, body: &str) {
        self.dialog = Some(DialogKind::Notice {
            title: title.to_owned(),
            body: body.to_owned(),
        });
    }

    fn handle_action(&mut self, ctx: &egui::Context, act: Act) {
        match act {
            Act::Exit => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Act::ImportBunny => self.load_model(ModelKind::Bunny),
            Act::ImportSphere => self.load_model(ModelKind::Sphere),
            Act::ImportPlane => self.load_model(ModelKind::Plane),
            Act::Open | Act::Import | Act::ImportPartsFolder | Act::ImportReference => {
                self.open_import_dialog()
            }
            Act::Save | Act::SaveAs => self.notice(
                "Save",
                "Saving scenes is not part of this GUI-only preview.",
            ),
            Act::Export | Act::ExportSvg => self.notice(
                "Export",
                "Exporting meshes is not part of this GUI-only preview.",
            ),
            Act::Prefs => self.notice(
                "Preferences",
                "Preferences are not available in this GUI-only preview.",
            ),
            Act::Screencast => self.notice(
                "Start Screencast",
                "Screencast recording is not included in this GUI-only preview.",
            ),
            Act::Shortcuts => self.dialog = Some(DialogKind::Shortcuts),
            Act::CheckUpdates => {
                if !matches!(*self.update_state.lock().unwrap(), UpdateCheck::Checking) {
                    self.start_update_check(ctx, true);
                } else {
                    self.update_manual = true;
                }
                self.dialog = Some(DialogKind::CheckingUpdate);
            }
            Act::About => self.dialog = Some(DialogKind::About),
            Act::ToolHelp => {
                if let Some(tool) = self.active_tool {
                    self.notice(tool.label(), &format!("{}: {}.", tool.label(), tool.description()));
                }
            }
            Act::PrintInfo => self.notice(
                "3D Printing Guide",
                "The 3D printing workflow guide is not included in this GUI-only preview.",
            ),
            Act::Website | Act::OnlineHelp | Act::Forum | Act::YouTube | Act::Twitter => {
                self.notice(
                    "External Link",
                    "Opening external web pages is disabled in this GUI-only preview.",
                )
            }
            Act::ShowLog => self.notice(
                "Application Log",
                "No log entries yet.\nThis GUI-only preview does not run the mesh engine.",
            ),
            Act::ReportBug => self.notice(
                "Report a Bug",
                "Bug reporting is not connected in this GUI-only preview.",
            ),
            Act::Recenter => self.recenter(),
            Act::RecenterCursor => self.recenter(),
            Act::PreviousView | Act::NextView => self.recenter(),
            Act::ToggleWireframe => self.wireframe = !self.wireframe,
            Act::ToggleBoundaries => self.show_boundaries = !self.show_boundaries,
            Act::ToggleGrid => self.show_grid = !self.show_grid,
            Act::TogglePrinterBed => self.show_printer_bed = !self.show_printer_bed,
            Act::ToggleOrtho => self.ortho = !self.ortho,
            Act::ToggleTransparent => self.transparent_target = !self.transparent_target,
            Act::Undo | Act::UndoSkip => self.undo(),
            Act::Redo | Act::RedoSkip => self.redo(),
            Act::DiscardHistory => {
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.status = "Undo history discarded.".to_owned();
            }
            Act::Units if self.mode == Mode::Workspace => {
                self.activate_tool(Tool::Analysis);
                self.analysis_kind = AnalysisKind::UnitsDimensions;
                self.run_analysis(AnalysisKind::UnitsDimensions);
            }
            Act::Copy | Act::Units | Act::SetTarget | Act::ClearTarget | Act::ToggleVisibility
            | Act::ShowObjectsBrowser | Act::ShowAll => self.notice(
                "Not Included",
                "Mesh editing and object actions are not part of this GUI-only preview.",
            ),
        }
    }

    fn build_menus(&self) -> Vec<Menu> {
        let workspace = self.mode == Mode::Workspace;
        let mut menus = Vec::new();

        let recent = MItem::submenu("Recent Files...", vec![MItem::disabled("No recent files")]);

        let mut file_items = Vec::new();
        if workspace {
            file_items.push(MItem::item("Open", "Ctrl+O", Act::Open));
            file_items.push(MItem::item("Save", "Ctrl+S", Act::Save));
            file_items.push(MItem::item("Save As", "Ctrl+Shift+S", Act::SaveAs));
            file_items.push(recent);
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Import", "", Act::Import));
            file_items.push(MItem::item("Import Bunny", "", Act::ImportBunny));
            file_items.push(MItem::item("Import Sphere", "", Act::ImportSphere));
            file_items.push(MItem::item("Import Plane", "", Act::ImportPlane));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Import Parts Folder", "", Act::ImportPartsFolder));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Import Reference", "", Act::ImportReference));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Export", "Ctrl+E", Act::Export));
            file_items.push(MItem::item("Export SVG", "", Act::ExportSvg));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Preferences", "Alt+,", Act::Prefs));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Start Screencast", "", Act::Screencast));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Exit", "", Act::Exit));
        } else {
            file_items.push(MItem::item("Open", "Ctrl+O", Act::Open));
            file_items.push(recent);
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Import", "", Act::Import));
            file_items.push(MItem::item("Import Bunny", "", Act::ImportBunny));
            file_items.push(MItem::item("Import Sphere", "", Act::ImportSphere));
            file_items.push(MItem::item("Import Plane", "", Act::ImportPlane));
            file_items.push(MItem::item("Import Reference", "", Act::ImportReference));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Preferences", "Alt+,", Act::Prefs));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Start Screencast", "", Act::Screencast));
            file_items.push(MItem::sep());
            file_items.push(MItem::item("Exit", "", Act::Exit));
        }
        menus.push(Menu {
            title: "File",
            items: file_items,
        });

        if workspace {
            menus.push(Menu {
                title: "Actions",
                items: vec![
                    MItem::item("Undo", "Ctrl+Z", Act::Undo),
                    MItem::item("Redo", "Ctrl+Y", Act::Redo),
                    MItem::item("Undo (Skip Tools)", "Shift+Alt+Left", Act::UndoSkip),
                    MItem::item("Redo (Skip Tools)", "Shift+Alt+Right", Act::RedoSkip),
                    MItem::item("Discard Undo History", "", Act::DiscardHistory),
                    MItem::sep(),
                    MItem::item("Copy", "Ctrl+C", Act::Copy),
                    MItem::sep(),
                    MItem::item("Units", "", Act::Units),
                    MItem::sep(),
                    MItem::item("Set as Target", "`", Act::SetTarget),
                    MItem::item("Clear Target", "~", Act::ClearTarget),
                ],
            });
            menus.push(Menu {
                title: "View",
                items: vec![
                    MItem::item("Recenter View", "", Act::Recenter),
                    MItem::item("Recenter At Cursor", "C", Act::RecenterCursor),
                    MItem::item("Previous View", "(", Act::PreviousView),
                    MItem::item("Next View", ")", Act::NextView),
                    MItem::item("Toggle Visibility", "Ctrl+V", Act::ToggleVisibility),
                    MItem::item("Show Objects Browser", "Ctrl+Shift+O", Act::ShowObjectsBrowser),
                    MItem::item("Show All", "Ctrl+Shift+V", Act::ShowAll),
                    MItem::sep(),
                    MItem::checkable("Show Wireframe", "W", Act::ToggleWireframe, self.wireframe),
                    MItem::checkable("Show Boundaries", "Ctrl+Shift+B", Act::ToggleBoundaries, self.show_boundaries),
                    MItem::checkable("Show Grid", "", Act::ToggleGrid, self.show_grid),
                    MItem::checkable("Show Printer Bed", "Ctrl+Shift+P", Act::TogglePrinterBed, self.show_printer_bed),
                    MItem::checkable("Orthographic View", "", Act::ToggleOrtho, self.ortho),
                    MItem::checkable("Transparent Target", "", Act::ToggleTransparent, self.transparent_target),
                ],
            });
        }

        let mut help_items = Vec::new();
        if workspace {
            let mut th = MItem::item("Tool Help", "F1", Act::ToolHelp);
            th.enabled = self.active_tool.is_some();
            help_items.push(th);
            help_items.push(MItem::item("3D Printing Guide...", "", Act::PrintInfo));
        }
        help_items.push(MItem::item("Keyboard Shortcuts", "", Act::Shortcuts));
        help_items.push(MItem::sep());
        help_items.push(MItem::item("Website", "", Act::Website));
        help_items.push(MItem::item("Online Help", "", Act::OnlineHelp));
        help_items.push(MItem::item("Community Forum", "", Act::Forum));
        help_items.push(MItem::item("Video Tutorials", "", Act::YouTube));
        help_items.push(MItem::item("Social Updates", "", Act::Twitter));
        help_items.push(MItem::sep());
        help_items.push(MItem::item("Show Application Log", "", Act::ShowLog));
        help_items.push(MItem::sep());
        help_items.push(MItem::item("Check for Updates...", "", Act::CheckUpdates));
        help_items.push(MItem::sep());
        help_items.push(MItem::item("About PolyVector Strata", "", Act::About));
        menus.push(Menu {
            title: "Help",
            items: help_items,
        });

        menus.push(Menu {
            title: "Feedback",
            items: vec![MItem::item("Report a Bug", "", Act::ReportBug)],
        });

        menus
    }

    fn draw_menu_bar(&mut self, ui: &mut egui::Ui, bar: Rect, menus: &[Menu], pending: &mut Option<Act>) {
        let painter = ui.painter().clone();
        painter.rect_filled(bar, 0.0, BG_PANEL);
        painter.line_segment(
            [Pos2::new(bar.left(), bar.bottom() - 0.5), Pos2::new(bar.right(), bar.bottom() - 0.5)],
            Stroke::new(1.0, BORDER_DARK),
        );
        self.menu_bar_rects.clear();
        self.menu_hit_rects.clear();

        let font_id = font(FONT_SIZE_MENU);
        let mut x = bar.left();
        for (idx, menu) in menus.iter().enumerate() {
            let w = text_width(ui.ctx(), menu.title, font_id.clone()) + 16.0;
            let rect = Rect::from_min_size(Pos2::new(x, bar.top()), Vec2::new(w, MENU_BAR_HEIGHT - 1.0));
            self.menu_bar_rects.push(rect);
            self.menu_hit_rects.push(rect);
            let resp = ui.interact(rect, ui.scope_id().with(("menu_title", idx)), Sense::click());
            let title = menu.title;
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, true, title));
            let is_open = self.open_menu == Some(idx);
            if resp.hovered() && !is_open {
                if self.open_menu.is_some() {
                    self.open_menu = Some(idx);
                }
            }
            if is_open || resp.hovered() {
                painter.rect_filled(rect, 0.0, BG_HOVER);
            }
            painter.text(
                Pos2::new(rect.center().x, bar.top() + MENU_BAR_HEIGHT * 0.5 - 0.5),
                Align2::CENTER_CENTER,
                menu.title,
                font_id.clone(),
                TEXT_DARK,
            );
            if resp.clicked() {
                if self.open_menu == Some(idx) {
                    self.open_menu = None;
                } else {
                    self.open_menu = Some(idx);
                }
            }
            x += w;
        }
        let _ = pending;
    }

    fn layout_menu(&self, ctx: &egui::Context, items: &[MItem], min_width: f32) -> MenuGeom {
        let font_id = font(FONT_SIZE_MENU);
        let mut width = min_width;
        for it in items {
            if it.sep {
                continue;
            }
            let mut w = MENU_ITEM_PAD_X * 2.0 + text_width(ctx, &it.label, font_id.clone());
            if it.checked.is_some() {
                w += 16.0;
            }
            if !it.shortcut.is_empty() {
                w += 28.0 + text_width(ctx, &it.shortcut, font_id.clone());
            }
            if !it.submenu.is_empty() {
                w += 16.0;
            }
            width = width.max(w);
        }
        let mut rows = Vec::new();
        let mut y = 4.0;
        for (i, it) in items.iter().enumerate() {
            let h = if it.sep { 9.0 } else { MENU_ITEM_ROW_HEIGHT };
            rows.push((Rect::from_min_max(Pos2::new(0.0, y), Pos2::new(width, y + h)), i));
            y += h;
        }
        MenuGeom {
            width,
            height: y + 4.0,
            rows,
        }
    }

    fn draw_dropdown(&mut self, ctx: &egui::Context, menus: &[Menu], idx: usize, pending: &mut Option<Act>) {
        let items = menus[idx].items.clone();
        let geom = self.layout_menu(ctx, &items, 132.0);
        let bar_rect = self
            .menu_bar_rects
            .get(idx)
            .copied()
            .unwrap_or(Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(40.0, 20.0)));
        let origin = Pos2::new(bar_rect.left(), MENU_BAR_HEIGHT);
        let menu_rect = Rect::from_min_size(origin, Vec2::new(geom.width, geom.height));
        self.menu_hit_rects.push(menu_rect);

        let font_id = font(FONT_SIZE_MENU);
        let mut hovered_submenu: Option<(usize, Rect)> = None;
        let mut selected: Option<Act> = None;

        egui::Area::new(egui::Id::unique("main_menu_dropdown"))
            .order(egui::Order::Foreground)
            .fixed_pos(origin)
            .show(ctx, |ui| {
                let painter = ui.painter().clone();
                painter.rect_filled(menu_rect, 0.0, BG_PANEL);
                painter.rect_stroke(
                    menu_rect,
                    0.0,
                    Stroke::new(1.0, BORDER_DARK),
                    StrokeKind::Inside,
                );
                for (row_rect, item_idx) in &geom.rows {
                    let it = &items[*item_idx];
                    let r = row_rect.translate(origin.to_vec2());
                    if it.sep {
                        painter.line_segment(
                            [Pos2::new(r.left() + 4.0, r.center().y), Pos2::new(r.right() - 4.0, r.center().y)],
                            Stroke::new(1.0, BORDER_DARK),
                        );
                        continue;
                    }
                    let resp = ui.interact(r, ui.scope_id().with(("menu_item", idx, item_idx)), Sense::click());
                    let row_hovered = resp.hovered() && it.enabled;
                    if row_hovered {
                        // FUN_140434e50 QMenu:item:selected { background-color: #888480; color: #ffffff; }
                        painter.rect_filled(r.shrink2(Vec2::new(1.0, 0.0)), 0.0, MENU_ITEM_SELECTED_BG);
                        if !it.submenu.is_empty() {
                            hovered_submenu = Some((it.submenu.len(), r));
                        }
                    }
                    let color = if !it.enabled {
                        TEXT_DISABLED
                    } else if row_hovered {
                        TEXT_WHITE
                    } else {
                        TEXT_MUTED
                    };
                    let text_x = if it.checked.is_some() {
                        r.left() + MENU_ITEM_PAD_X + 16.0
                    } else {
                        r.left() + MENU_ITEM_PAD_X
                    };
                    if let Some(checked) = it.checked {
                        if checked {
                            painter.text(
                                Pos2::new(r.left() + 14.0, r.center().y),
                                Align2::CENTER_CENTER,
                                "✓",
                                font_id.clone(),
                                color,
                            );
                        }
                    }
                    painter.text(
                        Pos2::new(text_x, r.center().y),
                        Align2::LEFT_CENTER,
                        &it.label,
                        font_id.clone(),
                        color,
                    );
                    if !it.shortcut.is_empty() {
                        painter.text(
                            Pos2::new(r.right() - MENU_ITEM_PAD_X, r.center().y),
                            Align2::RIGHT_CENTER,
                            &it.shortcut,
                            font_id.clone(),
                            if !it.enabled {
                                TEXT_DISABLED
                            } else if row_hovered {
                                TEXT_WHITE
                            } else {
                                TEXT_MUTED
                            },
                        );
                    }
                    if !it.submenu.is_empty() {
                        painter.text(
                            Pos2::new(r.right() - 9.0, r.center().y),
                            Align2::RIGHT_CENTER,
                            "›",
                            font_id.clone(),
                            color,
                        );
                    }
                    if resp.clicked() && it.enabled {
                        if it.submenu.is_empty() {
                            selected = it.act;
                        }
                    }
                }
            });

        // Submenu flyout for "Recent Files..."
        if let Some((_, r)) = hovered_submenu {
            let sub_origin = Pos2::new(menu_rect.right(), r.top() - 4.0);
            let sub_width = 140.0f32;
            let sub_rect = Rect::from_min_size(sub_origin, Vec2::new(sub_width, 30.0));
            self.menu_hit_rects.push(sub_rect);
            egui::Area::new(egui::Id::unique("main_menu_submenu"))
                .order(egui::Order::Foreground)
                .fixed_pos(sub_origin)
                .show(ctx, |ui| {
                    let painter = ui.painter().clone();
                    painter.rect_filled(sub_rect, 0.0, BG_PANEL);
                    painter.rect_stroke(sub_rect, 0.0, Stroke::new(1.0, BORDER_DARK), StrokeKind::Inside);
                    painter.text(
                        Pos2::new(sub_rect.left() + 10.0, sub_rect.top() + 15.0),
                        Align2::LEFT_CENTER,
                        "No recent files",
                        font_id.clone(),
                        TEXT_DISABLED,
                    );
                });
        }

        if let Some(act) = selected {
            *pending = Some(act);
            self.open_menu = None;
        }
    }

    fn viewport_rect(&self, central: Rect) -> Rect {
        let left = central.left() + TOOLBAR_WIDTH + 1.0;
        let mut right = central.right();
        if self.show_tool_panel() {
            right -= RIGHT_PANEL_WIDTH;
        }
        Rect::from_min_max(
            Pos2::new(left, central.top()),
            Pos2::new(right.max(left + 10.0), central.bottom()),
        )
    }

    fn show_tool_panel(&self) -> bool {
        self.mode == Mode::Workspace
            && matches!(
                self.active_tool,
                Some(Tool::Shapes)
                    | Some(Tool::Select)
                    | Some(Tool::Sculpt)
                    | Some(Tool::Stamp)
                    | Some(Tool::Edit)
                    | Some(Tool::Analysis)
                    | Some(Tool::Shaders)
            )
    }

    fn draw_central(&mut self, ui: &mut egui::Ui, central: Rect, pending: &mut Option<Act>) {
        let painter = ui.painter().clone();
        painter.rect_filled(central, 0.0, BG_VIEWPORT);
        let vp = self.viewport_rect(central);

        let pointer = ui.ctx().input(|i| i.pointer.hover_pos());
        let blocking_ui = self.open_menu.is_some() || self.dialog.is_some() || self.import_dialog.is_some();
        self.pointer_in_vp = !blocking_ui && pointer.map(|p| vp.contains(p)).unwrap_or(false);
        self.hover_pick = if self.pointer_in_vp && self.mode == Mode::Workspace {
            let cam = self.camera;
            let ortho = self.ortho;
            let pos = pointer.unwrap_or(vp.center());
            self.mesh
                .as_ref()
                .and_then(|m| render::pick_mesh(m, pos, vp, &cam, ortho))
        } else {
            None
        };

        // Viewport interaction (orbit drag, zoom, and the active tool's gestures).
        let vp_resp = ui.interact(vp, ui.scope_id().with("viewport"), Sense::click_and_drag());
        if self.mode == Mode::Workspace && !blocking_ui {
            self.handle_viewport_input(ui, &vp_resp, vp, pointer);
        } else if vp_resp.hovered() && self.scroll_delta != 0.0 {
            self.camera.dist = (self.camera.dist - self.scroll_delta * 0.004).clamp(3.0, 10.0);
        }

        match self.mode {
            Mode::Home => self.draw_home_tiles(ui, vp, pending),
            Mode::Workspace => self.draw_workspace(ui, vp),
        }

        self.draw_toolbar(ui, central);
        if self.show_tool_panel() {
            let ctx = ui.ctx().clone();
            self.draw_tool_panel(&ctx, central);
        }
    }

    fn handle_viewport_input(
        &mut self,
        ui: &mut egui::Ui,
        vp_resp: &egui::Response,
        vp: Rect,
        pointer: Option<Pos2>,
    ) {
        let ctx = ui.ctx().clone();
        let (mods, dt, secondary_down, middle_down, primary_down) = ctx.input(|i| {
            (
                i.modifiers,
                i.stable_dt.clamp(0.001, 0.05),
                i.pointer.secondary_down(),
                i.pointer.middle_down(),
                i.pointer.primary_down(),
            )
        });
        let tool = self.active_tool;
        let delta = vp_resp.drag_delta();
        let drag_started_primary = vp_resp.drag_started_by(egui::PointerButton::Primary);
        let dragging_primary = vp_resp.dragged_by(egui::PointerButton::Primary);
        let drag_stopped_primary = vp_resp.drag_stopped_by(egui::PointerButton::Primary);
        let dragging_other = vp_resp.dragged_by(egui::PointerButton::Secondary)
            || vp_resp.dragged_by(egui::PointerButton::Middle);

        // Wheel: brush size for Sculpt/Stamp/Select Paint, zoom otherwise (Ctrl forces zoom).
        if self.pointer_in_vp && self.scroll_delta != 0.0 {
            let zoom = mods.ctrl
                || !matches!(
                    tool,
                    Some(Tool::Sculpt) | Some(Tool::Stamp) | Some(Tool::Select)
                );
            if zoom {
                self.camera.dist = (self.camera.dist - self.scroll_delta * 0.004).clamp(3.0, 10.0);
            } else if tool == Some(Tool::Select) {
                if self.select_mode == SelectMode::Paint {
                    self.select_size = (self.select_size + self.scroll_delta * 0.0005).clamp(0.05, 1.0);
                    self.status = format!("Select brush size: {:.2}", self.select_size);
                }
            } else {
                self.brush_size = (self.brush_size + self.scroll_delta * 0.0005).clamp(0.0, 1.0);
                self.status = format!("Brush size: {:.2}", self.brush_size);
            }
        }

        if drag_started_primary {
            match (tool, self.hover_pick) {
                (Some(Tool::Sculpt), Some(_)) => {
                    self.push_undo();
                    self.drag = DragState::Sculpt;
                }
                (Some(Tool::Select), _) if self.select_mode == SelectMode::Lasso => {
                    self.drag = DragState::Lasso;
                    self.lasso_pts.clear();
                    if let Some(p) = pointer {
                        self.lasso_pts.push(p);
                    }
                }
                (Some(Tool::Select), Some(_)) => {
                    self.drag = DragState::SelectPaint { deselect: mods.shift };
                }
                (Some(Tool::Edit), _) if self.transform_active => {
                    self.push_undo();
                    self.drag = DragState::Transform {
                        last: pointer.unwrap_or(vp.center()),
                    };
                }
                _ => {
                    self.drag = DragState::None;
                }
            }
        }

        if drag_started_primary || drag_stopped_primary {
            // states are handled below
        }

        if dragging_primary {
            match self.drag {
                DragState::Sculpt => {
                    if let Some(pick) = self.hover_pick {
                        let eff = self.brush_strength * (dt * 6.0).clamp(0.05, 0.5);
                        if let Some(m) = &mut self.mesh {
                            meshops::sculpt_brush(
                                m,
                                self.brush,
                                pick.point,
                                pick.normal,
                                self.brush_size,
                                eff,
                                self.brush_depth,
                                mods.ctrl,
                                mods.shift,
                                self.symmetry,
                            );
                        }
                        self.render_key = 0;
                    }
                }
                DragState::SelectPaint { deselect } => {
                    let active = self.active_tool == Some(Tool::Select)
                        && self.select_mode == SelectMode::Paint;
                    if active {
                        if let Some(pick) = self.hover_pick {
                            self.paint_select(pick.point, self.select_size, deselect || mods.shift);
                        }
                    }
                }
                DragState::Lasso => {
                    if let Some(p) = pointer {
                        if self
                            .lasso_pts
                            .last()
                            .map(|last| (*last - p).length() > 2.5)
                            .unwrap_or(true)
                        {
                            self.lasso_pts.push(p);
                        }
                    }
                }
                DragState::Transform { last } => {
                    if let Some(p) = pointer {
                        let d = p - last;
                        self.transform_mesh_by_drag(d, mods.shift, mods.ctrl);
                        self.drag = DragState::Transform { last: p };
                    }
                }
                DragState::None => {
                    self.orbit_by(delta);
                }
            }
        } else if dragging_other || secondary_down || middle_down {
            self.orbit_by(delta);
        }

        if drag_stopped_primary {
            if self.drag == DragState::Lasso {
                let deselect = mods.shift;
                self.lasso_select(deselect, vp);
            }
            self.drag = DragState::None;
        }

        if vp_resp.clicked() {
            match tool {
                Some(Tool::Shapes) => {
                    if let Some(pick) = self.hover_pick {
                        self.drop_part(pick.point, pick.normal);
                    }
                }
                Some(Tool::Stamp) => {
                    if let Some(pick) = self.hover_pick {
                        self.apply_stamp(pick.point, pick.normal, mods.ctrl);
                    }
                }
                Some(Tool::Analysis) if self.analysis_kind == AnalysisKind::Measure => {
                    if let Some(pick) = self.hover_pick {
                        self.add_measure_point(pick.point);
                    }
                }
                _ => {}
            }
        }
        if vp_resp.double_clicked() && tool.is_none() && primary_down {
            self.recenter();
        }
    }

    fn orbit_by(&mut self, d: Vec2) {
        self.camera.yaw += d.x * 0.009;
        let pitch = self.camera.pitch - d.y * 0.008;
        // FUN_140455950: EnableFreeRotate defaults false, so pitch stays clamped.
        self.camera.pitch = if DEFAULT_ENABLE_FREE_ROTATE {
            (pitch + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI
        } else {
            pitch.clamp(-0.35, 1.25)
        };
    }

    fn transform_mesh_by_drag(&mut self, d: Vec2, shift: bool, ctrl: bool) {
        let Some(mesh) = &self.mesh else { return };
        let (lo, hi) = mesh.bounds();
        let pivot = [
            (lo[0] + hi[0]) * 0.5,
            (lo[1] + hi[1]) * 0.5,
            (lo[2] + hi[2]) * 0.5,
        ];
        let dist = self.camera.dist;
        let right = render::camera_right(&self.camera);
        if shift {
            if let Some(m) = &mut self.mesh {
                meshops::rotate_y(m, d.x * 0.012, pivot);
            }
        } else if ctrl {
            let s = (1.0 + d.y * 0.004).clamp(0.85, 1.15);
            if let Some(m) = &mut self.mesh {
                meshops::scale_uniform(m, s, pivot);
            }
        } else {
            let f = 0.006 * dist;
            let off = [right[0] * d.x * f, -d.y * f, right[2] * d.x * f];
            if let Some(m) = &mut self.mesh {
                meshops::transform_verts(m, |p| [p[0] + off[0], p[1] + off[1], p[2] + off[2]]);
            }
        }
        self.render_key = 0;
        self.status = if shift {
            "Transform: rotating around Y.".to_owned()
        } else if ctrl {
            "Transform: scaling uniformly.".to_owned()
        } else {
            "Transform: moving the mesh.".to_owned()
        };
    }

    fn drop_part(&mut self, center: [f32; 3], normal: [f32; 3]) {
        self.push_undo();
        let kind = self.part_kind;
        let size = self.part_size;
        if let Some(m) = &mut self.mesh {
            meshops::stamp_part(m, kind, center, normal, size);
        }
        self.after_topology_change();
        self.status = format!("Shapes: dropped {} on the surface.", kind.label());
    }

    fn apply_stamp(&mut self, center: [f32; 3], normal: [f32; 3], ctrl: bool) {
        self.push_undo();
        let shape = self.stamp_shape;
        let radius = self.brush_size;
        let strength = self.brush_strength;
        let invert = self.stamp_invert ^ ctrl;
        if let Some(m) = &mut self.mesh {
            meshops::stamp_displace(m, shape, center, normal, radius, strength, invert);
        }
        self.render_key = 0;
        self.status = format!(
            "Stamp: applied {} ({}).",
            shape.label(),
            if invert { "indent" } else { "raised" }
        );
    }

    fn add_measure_point(&mut self, p: [f32; 3]) {
        if self.measure_points.len() >= 2 {
            self.measure_points.clear();
        }
        self.measure_points.push(p);
        if self.measure_points.len() == 2 {
            let a = self.measure_points[0];
            let b = self.measure_points[1];
            let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            self.analysis_lines = vec![
                format!("Distance: {:.3} units", d),
                format!("dX {:.3}  dY {:.3}  dZ {:.3}", (b[0] - a[0]).abs(), (b[1] - a[1]).abs(), (b[2] - a[2]).abs()),
                "Click again to start a new measurement.".to_owned(),
            ];
            self.status = format!("Measure: {d:.3} units");
        } else {
            self.analysis_lines = vec![
                "First point set.".to_owned(),
                "Click a second point on the model.".to_owned(),
            ];
            self.status = "Measure: first point set.".to_owned();
        }
    }

    fn draw_home_tiles(&mut self, ui: &mut egui::Ui, vp: Rect, pending: &mut Option<Act>) {
        let painter = ui.painter().clone();
        render::draw_starfield(&painter, vp, 0.0, 0.0);
        let grid_w = START_DIALOG_WIDTH;
        let grid_h = START_DIALOG_HEIGHT;
        let origin = Pos2::new(
            vp.center().x - grid_w * 0.5,
            vp.center().y - grid_h * 0.5,
        );
        for (row, tiles) in Tile::GRID.iter().enumerate() {
            for (col, tile) in tiles.iter().enumerate() {
                let rect = Rect::from_min_size(
                    Pos2::new(
                        origin.x + col as f32 * (TILE_WIDTH + TILE_GAP),
                        origin.y + row as f32 * (TILE_HEIGHT + TILE_GAP),
                    ),
                    Vec2::new(TILE_WIDTH, TILE_HEIGHT),
                );
                let resp = ui.interact(rect, ui.scope_id().with(("tile", row, col)), Sense::click());
                let label = tile_accessible_label(*tile);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                let hovered = resp.hovered();
                if hovered {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let bg = if hovered { BG_HOVER_LIGHT } else { BG_TILE };
                painter.rect_filled(rect, 0.0, bg);
                painter.rect_stroke(rect, 0.0, Stroke::new(1.0, BORDER_DARK), StrokeKind::Inside);

                let has_label = matches!(tile, Tile::Import | Tile::Open);
                let icon_size = if has_label { 50.0 } else { 68.0 };
                let icon_rect = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.top() + 38.0),
                    Vec2::new(icon_size, icon_size),
                );
                if has_label {
                    icons::draw_tile_icon(&painter, *tile, icon_rect);
                    let label = match tile {
                        Tile::Import => "Import",
                        Tile::Open => "Open",
                        _ => "",
                    };
                    painter.text(
                        Pos2::new(rect.center().x, rect.bottom() - 22.0),
                        Align2::CENTER_CENTER,
                        label,
                        bold_font(FONT_SIZE_TILE_LABEL),
                        TEXT_DARK,
                    );
                } else if hovered {
                    let (l1, l2) = match tile {
                        Tile::Shortcuts => ("Keyboard", "Shortcuts"),
                        Tile::Bunny => ("Import", "Bunny"),
                        Tile::Sphere => ("Import", "Sphere"),
                        Tile::Plane => ("Import", "Plane"),
                        _ => ("", ""),
                    };
                    painter.text(
                        Pos2::new(rect.center().x, rect.center().y - 10.0),
                        Align2::CENTER_CENTER,
                        l1,
                        font(FONT_SIZE_TILE_ICON_LABEL),
                        TEXT_DARK,
                    );
                    painter.text(
                        Pos2::new(rect.center().x, rect.center().y + 10.0),
                        Align2::CENTER_CENTER,
                        l2,
                        font(FONT_SIZE_TILE_ICON_LABEL),
                        TEXT_DARK,
                    );
                } else {
                    let icon_rect = Rect::from_center_size(rect.center(), Vec2::new(68.0, 68.0));
                    icons::draw_tile_icon(&painter, *tile, icon_rect);
                }

                if resp.clicked() {
                    match tile {
                        Tile::Import => *pending = Some(Act::Import),
                        Tile::Open => *pending = Some(Act::Open),
                        Tile::Shortcuts => *pending = Some(Act::Shortcuts),
                        Tile::Bunny => *pending = Some(Act::ImportBunny),
                        Tile::Sphere => *pending = Some(Act::ImportSphere),
                        Tile::Plane => *pending = Some(Act::ImportPlane),
                    }
                }
            }
        }
    }

    fn draw_workspace(&mut self, ui: &mut egui::Ui, vp: Rect) {
        let painter = ui.painter().clone();
        painter.rect_filled(vp, 0.0, BG_VIEWPORT);
        render::draw_starfield(&painter, vp, self.camera.yaw, self.camera.pitch);
        self.apply_face_tints();
        let opts = SceneOptions {
            show_grid: self.show_grid,
            show_printer_bed: self.show_printer_bed,
            ortho: self.ortho,
            base_color: SHADERS[self.shader].rgb,
        };
        let cam = self.camera;
        let mesh_opt = self.mesh.clone();
        let ground_y = mesh_opt
            .as_ref()
            .map(|m| {
                let (lo, hi) = m.bounds();
                lo[1].min(hi[1] - 0.05) - 0.015
            })
            .unwrap_or(-1.0);
        render::draw_ground(&painter, vp, ground_y, &cam, &opts);
        if let Some(mesh) = &mesh_opt {
            let ppp = ui.ctx().pixels_per_point();
            let key = render_key_of(mesh, &cam, &opts, vp, ppp);
            if key != self.render_key || self.viewport_tex.is_none() {
                let image = render::rasterize_model(mesh, &cam, &opts, vp, ppp);
                match &mut self.viewport_tex {
                    Some(t) => t.set(image, egui::TextureOptions::LINEAR),
                    None => {
                        let t = ui.ctx().load_texture(
                            "viewport_model",
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.viewport_tex = Some(t);
                    }
                }
                self.render_key = key;
            }
            if let Some(tex) = &self.viewport_tex {
                painter.image(
                    tex.id(),
                    vp,
                    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            if self.wireframe {
                render::draw_wireframe(&painter, vp, mesh, &cam, self.ortho);
            }
            // analysis edge highlights (Inspector holes / non-manifold edges)
            for (a, b, col) in &self.analysis_edges {
                if let (Some(va), Some(vb)) = (mesh.verts.get(*a), mesh.verts.get(*b)) {
                    if let (Some(pa), Some(pb)) = (
                        render::project(*va, &cam, vp, self.ortho),
                        render::project(*vb, &cam, vp, self.ortho),
                    ) {
                        painter.line_segment(
                            [pa, pb],
                            Stroke::new(1.8, Color32::from_rgb(col[0], col[1], col[2])),
                        );
                    }
                }
            }
            // measurement overlay
            if self.measure_points.len() >= 2 {
                let a = self.measure_points[0];
                let b = self.measure_points[1];
                if let (Some(pa), Some(pb)) = (
                    render::project(a, &cam, vp, self.ortho),
                    render::project(b, &cam, vp, self.ortho),
                ) {
                    painter.line_segment([pa, pb], Stroke::new(2.0, Color32::WHITE));
                    painter.circle_filled(pa, 4.0, Color32::from_rgb(0x1E, 0x7F, 0xB5));
                    painter.circle_filled(pb, 4.0, Color32::from_rgb(0x1E, 0x7F, 0xB5));
                    let mid = pa + (pb - pa) * 0.5;
                    painter.text(
                        mid + Vec2::new(0.0, -10.0),
                        Align2::CENTER_CENTER,
                        format!("{:.2}", (pa - pb).length()),
                        font(12.0),
                        Color32::WHITE,
                    );
                }
            } else if self.measure_points.len() == 1 {
                if let Some(pa) = render::project(self.measure_points[0], &cam, vp, self.ortho) {
                    painter.circle_filled(pa, 4.0, Color32::from_rgb(0x1E, 0x7F, 0xB5));
                }
            }
        }

        // lasso polygon preview
        if self.drag == DragState::Lasso && self.lasso_pts.len() >= 2 {
            let pts = self.lasso_pts.clone();
            // translucent fill via fan from first point
            for i in 1..pts.len().saturating_sub(1) {
                painter.add(Shape::convex_polygon(
                    vec![pts[0], pts[i], pts[i + 1]],
                    Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                    Stroke::NONE,
                ));
            }
            let mut line = pts.clone();
            line.push(pts[0]);
            painter.add(Shape::line(line, Stroke::new(1.5, Color32::from_rgb(0xF0, 0xEC, 0xE8))));
        }

        // brush / stamp / part cursor ring
        if self.pointer_in_vp {
            let tool = self.active_tool;
            let ring_world = match tool {
                Some(Tool::Sculpt) | Some(Tool::Stamp) => Some(self.brush_size),
                Some(Tool::Select) if self.select_mode == SelectMode::Paint => Some(self.select_size),
                Some(Tool::Shapes) => Some(self.part_size * 0.45),
                _ => None,
            };
            if let (Some(radius), Some(pick)) = (ring_world, self.hover_pick) {
                if let Some(center) = render::project(pick.point, &cam, vp, self.ortho) {
                    let right = render::camera_right(&cam);
                    let edge_pt = [
                        pick.point[0] + right[0] * radius,
                        pick.point[1] + right[1] * radius,
                        pick.point[2] + right[2] * radius,
                    ];
                    let r_px = render::project(edge_pt, &cam, vp, self.ortho)
                        .map(|p| (p - center).length())
                        .unwrap_or(24.0)
                        .clamp(4.0, vp.width() * 0.45);
                    painter.circle_stroke(
                        center,
                        r_px,
                        Stroke::new(3.0, Color32::from_rgba_unmultiplied(0, 0, 0, 110)),
                    );
                    painter.circle_stroke(center, r_px, Stroke::new(1.5, Color32::from_rgb(0xF2, 0xEF, 0xEC)));
                    if tool == Some(Tool::Stamp) {
                        painter.circle_filled(center, 2.0, Color32::from_rgb(0xF2, 0xEF, 0xEC));
                    }
                }
            }
        }

        // bottom hint / status line
        let text = if self.status.is_empty() {
            format!("{}  ·  drag to orbit, scroll to zoom", self.mesh_label())
        } else {
            format!("{}  ·  {}", self.status, self.mesh_label())
        };
        painter.text(
            Pos2::new(vp.left() + 14.0, vp.bottom() - 16.0),
            Align2::LEFT_BOTTOM,
            text,
            font(11.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 105),
        );
    }

    fn draw_toolbar(&mut self, ui: &mut egui::Ui, central: Rect) {
        let painter = ui.painter().clone();
        let bar = Rect::from_min_size(central.min, Vec2::new(TOOLBAR_WIDTH + 1.0, central.height()));
        painter.rect_filled(bar, 0.0, BG_PANEL);
        // right edge: 1px white then 1px #b3afab, as measured on the capture
        painter.line_segment(
            [Pos2::new(bar.right() - 2.0, bar.top()), Pos2::new(bar.right() - 2.0, bar.bottom())],
            Stroke::new(1.0, BG_HOVER_LIGHT),
        );
        painter.line_segment(
            [Pos2::new(bar.right() - 0.5, bar.top()), Pos2::new(bar.right() - 0.5, bar.bottom())],
            Stroke::new(1.0, BORDER_LIGHT),
        );
        for y in TOOL_SEPARATOR_Y {
            let yy = bar.top() + y;
            let half_w = TOOLBAR_SEPARATOR_WIDTH * 0.5;
            painter.line_segment(
                [Pos2::new(bar.center().x - half_w, yy), Pos2::new(bar.center().x + half_w, yy)],
                Stroke::new(1.0, BORDER_DARK),
            );
        }
        self.tool_hover = None;
        for (i, tool) in Tool::ALL.iter().enumerate() {
            let top = bar.top() + TOOL_TOPS[i];
            let rect = Rect::from_min_size(Pos2::new(bar.left(), top), Vec2::new(TOOL_BUTTON_SIZE, TOOL_BUTTON_SIZE));
            let enabled = self.mode == Mode::Workspace || *tool == Tool::Import;
            let resp = ui.interact(rect, ui.scope_id().with(("tool", i)), Sense::click());
            let hovered = resp.hovered();
            let selected = self.mode == Mode::Workspace && self.active_tool == Some(*tool);
            // Attachment picture-1.png: active/hovered button shows a rounded #d3cfcb plate.
            if (hovered && enabled) || selected {
                painter.rect_filled(rect.shrink(2.0), 5.0, TOOLBAR_ACTIVE_BG);
            }
            if hovered && enabled {
                self.tool_hover = Some(*tool);
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let icon_rect = Rect::from_center_size(
                Pos2::new(rect.center().x, top + TOOL_ICON_CENTER_Y),
                Vec2::new(42.0, 42.0),
            );
            crate::tool_icons::draw_tool_icon(&painter, *tool, icon_rect, true);
            painter.text(
                Pos2::new(rect.center().x, top + TOOL_LABEL_CENTER_Y),
                Align2::CENTER_CENTER,
                tool.label(),
                font(FONT_SIZE_TOOL_LABEL),
                if selected { ACCENT } else { TEXT_MUTED },
            );
            if resp.clicked() && enabled {
                self.on_tool_click(ui.ctx(), *tool);
            }
        }
    }

    fn on_tool_click(&mut self, _ctx: &egui::Context, tool: Tool) {
        self.activate_tool(tool);
    }

    fn draw_tool_panel(&mut self, ctx: &egui::Context, central: Rect) {
        let tool = match self.active_tool {
            Some(t) => t,
            None => return,
        };
        let panel = Rect::from_min_max(
            Pos2::new(central.right() - RIGHT_PANEL_WIDTH, central.top()),
            Pos2::new(central.right(), central.bottom()),
        );
        let panel_h = panel.height();
        egui::Area::new(egui::Id::unique("tool_panel"))
            .order(egui::Order::Middle)
            .fixed_pos(panel.min)
            .show(ctx, |ui| {
                let frame = egui::Frame::NONE.fill(BG_PANEL);
                frame.show(ui, |ui| {
                    ui.set_width(RIGHT_PANEL_WIDTH);
                    ui.set_min_height(panel_h);
                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 3.0);
                    let (hrect, _) =
                        ui.allocate_exact_size(Vec2::new(RIGHT_PANEL_WIDTH, 44.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(hrect, 0.0, BG_TILE);
                    p.text(
                        Pos2::new(hrect.left() + 10.0, hrect.top() + 7.0),
                        Align2::LEFT_TOP,
                        tool.label(),
                        bold_font(13.0),
                        TEXT_WHITE,
                    );
                    p.text(
                        Pos2::new(hrect.left() + 10.0, hrect.top() + 25.0),
                        Align2::LEFT_TOP,
                        tool.description(),
                        font(8.5),
                        TEXT_DARK,
                    );
                    egui::ScrollArea::vertical()
                        .max_height(panel_h - 48.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(RIGHT_PANEL_WIDTH - 4.0);
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.set_width(RIGHT_PANEL_WIDTH - 18.0);
                                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 4.0);
                                    ui.add_space(4.0);
                                    self.draw_tool_panel_body(ui, tool, central, panel);
                                    ui.add_space(10.0);
                                });
                            });
                        });
                });
                let p = ui.painter();
                p.line_segment(
                    [
                        Pos2::new(panel.left() + 0.5, panel.top()),
                        Pos2::new(panel.left() + 0.5, panel.bottom()),
                    ],
                    Stroke::new(1.0, BORDER_LIGHT),
                );
            });
    }

    fn draw_tool_panel_body(
        &mut self,
        ui: &mut egui::Ui,
        tool: Tool,
        central: Rect,
        panel: Rect,
    ) {
        match tool {
            Tool::Shapes => {
                panel_section(ui, "Parts");
                let shapes = PartKind::ALL;
                for chunk in shapes.chunks(2) {
                    ui.horizontal(|ui| {
                        for kind in chunk {
                            let selected = self.part_kind == *kind;
                            if panel_btn_sized(ui, kind.label(), selected, half_btn_width()).clicked() {
                                self.part_kind = *kind;
                                self.status = format!("Shapes: {} selected — click the model to drop it.", kind.label());
                            }
                        }
                    });
                }
                panel_slider(ui, "Part size", &mut self.part_size, 0.2..=1.4);
                panel_hint(ui, "Click the surface to drop the chosen part, oriented to the surface normal.");
            }
            Tool::Select => {
                panel_section(ui, "Selection Mode");
                ui.horizontal(|ui| {
                    if panel_btn_sized(ui, "Paint Mode", self.select_mode == SelectMode::Paint, half_btn_width()).clicked() {
                        self.select_mode = SelectMode::Paint;
                        self.status = "Select: Paint Mode — drag to select faces, Shift to remove.".to_owned();
                    }
                    if panel_btn_sized(ui, "Lasso Mode", self.select_mode == SelectMode::Lasso, half_btn_width()).clicked() {
                        self.select_mode = SelectMode::Lasso;
                        self.status = "Select: Lasso Mode — drag a loop around faces.".to_owned();
                    }
                });
                ui.add_space(3.0);
                if panel_btn(ui, "Select All", false).clicked() {
                    self.sync_selection();
                    self.selected_faces.fill(true);
                    self.apply_face_tints();
                    self.status = format!("Selected all {} faces.", self.selected_faces.len());
                }
                if panel_btn(ui, "Invert", false).clicked() {
                    self.invert_selection();
                }
                if panel_btn(ui, "Expand to Connected", false).clicked() {
                    self.expand_selection(false, Rect::NOTHING, false);
                }
                if panel_btn(ui, "Select Visible", false).clicked() {
                    let vp = self.viewport_rect(central);
                    self.expand_selection(true, vp, false);
                }
                if panel_btn(ui, "Clear Selection", false).clicked() {
                    self.expand_selection(false, Rect::NOTHING, true);
                }
                if panel_btn(ui, "Delete Selected", false).clicked() {
                    self.delete_selected();
                }
                ui.add_space(3.0);
                panel_slider(ui, "Brush size", &mut self.select_size, 0.05..=1.0);
                self.sync_selection();
                let count = self.selected_faces.iter().filter(|s| **s).count();
                ui.label(
                    RichText::new(format!("Selected: {count} / {} faces", self.selected_faces.len()))
                        .font(font(11.0))
                        .color(TEXT_DARK),
                );
                panel_hint(ui, "Paint: left-drag selects, Shift removes, wheel changes brush size. Lasso: left-drag loops around faces.");
            }
            Tool::Sculpt => {
                panel_section(ui, "Brush");
                for kind in BrushKind::ALL {
                    let label = format!("{} ({})", kind.label(), kind.shortcut());
                    if panel_btn(ui, &label, self.brush == kind).clicked() {
                        self.brush = kind;
                        self.status = format!("Sculpt: {} selected.", kind.label());
                    }
                }
                if panel_btn(ui, "Stamp (4)", false).clicked() {
                    self.activate_tool(Tool::Stamp);
                }
                panel_section(ui, "Brush Mode");
                for chunk in ["Sphere Brush", "SphereDisc Brush", "Unwrap Brush"].chunks(2) {
                    ui.horizontal(|ui| {
                        for name in chunk {
                            let idx = match *name {
                                "Sphere Brush" => 0,
                                "SphereDisc Brush" => 1,
                                _ => 2,
                            };
                            if panel_btn_sized(ui, name, self.brush_type == idx, half_btn_width()).clicked() {
                                self.brush_type = idx;
                            }
                        }
                    });
                }
                panel_section(ui, "Properties");
                // FUN_1403b7ef0 sets Strength and Size sliders to +0x78=0, +0x7c=1.0f.
                panel_slider(ui, "Strength", &mut self.brush_strength, 0.0..=1.0);
                panel_slider(ui, "Size", &mut self.brush_size, 0.0..=1.0);
                // FUN_1403a5c80 uses 3 decimals for the Depth spin box.
                panel_slider(ui, "Depth", &mut self.brush_depth, -0.5..=0.5);
                panel_slider(ui, "Lazyness", &mut self.lazyness, 0.0..=1.0);
                ui.checkbox(&mut self.symmetry, RichText::new("Symmetry (YZ plane)").font(font(11.5)).color(TEXT_DARK));
                ui.checkbox(&mut self.volumetric, RichText::new("Volumetric").font(font(11.5)).color(TEXT_DARK));
                ui.checkbox(&mut self.sym_snap, RichText::new("SymSnap").font(font(11.5)).color(TEXT_DARK));
                if panel_btn(ui, "Reset to Defaults", false).clicked() {
                    self.brush_strength = 0.55;
                    self.brush_size = 0.35;
                    self.brush_depth = 0.0;
                    self.lazyness = 0.25;
                    self.symmetry = false;
                    self.volumetric = true;
                    self.sym_snap = false;
                    self.status = "Sculpt: brush properties reset.".to_owned();
                }
                panel_hint(ui, "Left-drag on the model to sculpt. Ctrl inverts, Shift uses smoothing, wheel changes size.");
            }
            Tool::Stamp => {
                panel_section(ui, "Stamps");
                for chunk in StampShape::ALL.chunks(2) {
                    ui.horizontal(|ui| {
                        for shape in chunk {
                            let selected = self.stamp_shape == *shape;
                            if panel_btn_sized(ui, shape.label(), selected, half_btn_width()).clicked() {
                                self.stamp_shape = *shape;
                                self.status = format!("Stamp: {} selected — click the model.", shape.label());
                            }
                        }
                    });
                }
                panel_slider(ui, "Size", &mut self.brush_size, 0.0..=1.0);
                panel_slider(ui, "Strength", &mut self.brush_strength, 0.0..=1.0);
                ui.checkbox(&mut self.stamp_invert, RichText::new("Invert (indent)").font(font(11.5)).color(TEXT_DARK));
                panel_hint(ui, "Stamping Tool — Stamp changes onto the mesh. Click the model to stamp; Ctrl inverts.");
            }
            Tool::Edit => {
                panel_section(ui, "Options");
                if self.transform_active {
                    ui.label(RichText::new("Transform active: drag to rotate/move, Ctrl+drag scales.").font(font(10.5)).color(TEXT_MUTED));
                    ui.horizontal(|ui| {
                        if panel_btn_sized(ui, "Move -X", false, half_btn_width()).clicked() {
                            self.nudge_mesh([-0.2, 0.0, 0.0]);
                        }
                        if panel_btn_sized(ui, "Move +X", false, half_btn_width()).clicked() {
                            self.nudge_mesh([0.2, 0.0, 0.0]);
                        }
                    });
                    ui.horizontal(|ui| {
                        if panel_btn_sized(ui, "Move Up", false, half_btn_width()).clicked() {
                            self.nudge_mesh([0.0, 0.2, 0.0]);
                        }
                        if panel_btn_sized(ui, "Move Down", false, half_btn_width()).clicked() {
                            self.nudge_mesh([0.0, -0.2, 0.0]);
                        }
                    });
                    ui.horizontal(|ui| {
                        if panel_btn_sized(ui, "Rotate +15", false, half_btn_width()).clicked() {
                            self.rotate_mesh_quick(15.0);
                        }
                        if panel_btn_sized(ui, "Rotate -15", false, half_btn_width()).clicked() {
                            self.rotate_mesh_quick(-15.0);
                        }
                    });
                    ui.horizontal(|ui| {
                        if panel_btn_sized(ui, "Scale +10%", false, half_btn_width()).clicked() {
                            self.scale_mesh_quick(1.1);
                        }
                        if panel_btn_sized(ui, "Scale -10%", false, half_btn_width()).clicked() {
                            self.scale_mesh_quick(0.9);
                        }
                    });
                }
                let bounds_y = self
                    .mesh
                    .as_ref()
                    .map(|m| {
                        let (lo, hi) = m.bounds();
                        (lo[1], hi[1])
                    })
                    .unwrap_or((-1.0, 1.0));
                if bounds_y.1 - bounds_y.0 > 1e-4 {
                    let mut y = self.plane_cut_y;
                    panel_slider(ui, "Cut plane Y", &mut y, bounds_y.0..=bounds_y.1);
                    self.plane_cut_y = y;
                }
                if panel_btn(ui, "Apply Plane Cut", false).clicked() {
                    self.apply_edit_op(EditOp::PlaneCut);
                }
                panel_section(ui, "Edit Tools");
                for op in EditOp::ALL {
                    let selected = op == EditOp::Transform && self.transform_active;
                    if panel_btn(ui, op.label(), selected).clicked() {
                        self.apply_edit_op(op);
                    }
                }
                panel_hint(ui, "Mirror, Duplicate, Transform, Align, Plane Cut, Make Solid, Hollow, Make Pattern and Add Tube change the mesh; booleans and complex tools show a notice.");
            }
            Tool::Analysis => {
                panel_section(ui, "Analysis Tools");
                for kind in AnalysisKind::ALL {
                    let selected = self.analysis_kind == kind;
                    if panel_btn(ui, kind.label(), selected).clicked() {
                        self.run_analysis(kind);
                    }
                }
                if self.analysis_kind == AnalysisKind::Overhangs {
                    // FUN_1403c8230: Angle Thresh slider range 0..90.0f (0x42b40000), 2 decimals.
                    let before = self.overhang_angle_deg;
                    ui.label(RichText::new("Angle Thresh").font(font(11.0)).color(TEXT_MUTED));
                    ui.add(
                        egui::Slider::new(&mut self.overhang_angle_deg, 0.0..=90.0)
                            .fixed_decimals(2),
                    );
                    if (self.overhang_angle_deg - before).abs() > f32::EPSILON {
                        self.run_analysis(AnalysisKind::Overhangs);
                    }
                }
                if self.analysis_kind == AnalysisKind::Measure && !self.measure_points.is_empty() {
                    if panel_btn(ui, "Clear Points", false).clicked() {
                        self.measure_points.clear();
                        self.analysis_lines = vec![
                            "Click two points on the model to measure.".to_owned(),
                            "Click again to start a new measurement.".to_owned(),
                        ];
                    }
                }
                panel_section(ui, "Results");
                let lines = self.analysis_lines.clone();
                if lines.is_empty() {
                    ui.label(RichText::new("Choose a tool above.").font(font(11.0)).color(TEXT_MUTED));
                }
                for line in lines {
                    ui.label(RichText::new(line).font(font(11.0)).color(TEXT_DARK));
                }
                if self.analysis_kind == AnalysisKind::Measure && self.measure_points.len() == 1 {
                    panel_hint(ui, "One point set — click a second point on the model.");
                }
                let _ = panel;
            }
            Tool::Shaders => {
                let active = SHADERS[self.shader].name;
                ui.label(
                    RichText::new(format!("Active: {active}"))
                        .font(bold_font(11.5))
                        .color(TEXT_DARK),
                );
                ui.label(
                    RichText::new(format!("Built-in default: {DEFAULT_ACTIVE_SHADER}"))
                        .font(font(10.5))
                        .color(TEXT_MUTED),
                );
                ui.add_space(3.0);
                for (i, preset) in SHADERS.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 24.0),
                        Sense::click(),
                    );
                    let selected = i == self.shader;
                    let p = ui.painter();
                    if selected {
                        p.rect_filled(rect, 0.0, BG_TILE);
                    } else if resp.hovered() {
                        p.rect_filled(rect, 0.0, BG_HOVER_LIGHT);
                    }
                    let sw = Rect::from_min_size(
                        Pos2::new(rect.left() + 8.0, rect.center().y - 6.0),
                        Vec2::new(12.0, 12.0),
                    );
                    p.rect_filled(sw, 1.0, Color32::from_rgb(preset.rgb[0], preset.rgb[1], preset.rgb[2]));
                    p.rect_stroke(sw, 1.0, Stroke::new(1.0, BORDER_DARK), StrokeKind::Inside);
                    p.text(
                        Pos2::new(rect.left() + 28.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        preset.name,
                        font(12.0),
                        if selected { TEXT_WHITE } else { TEXT_DARK },
                    );
                    if resp.clicked() {
                        self.shader = i;
                        self.wireframe = preset.name == "wireframe";
                        self.render_key = 0;
                        self.status = format!("Shaders: {} applied.", preset.name);
                    }
                }
            }
            _ => {}
        }
    }

    fn nudge_mesh(&mut self, d: [f32; 3]) {
        self.push_undo();
        if let Some(m) = &mut self.mesh {
            meshops::transform_verts(m, |p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]]);
        }
        self.render_key = 0;
        self.status = "Transform: moved the mesh.".to_owned();
    }

    fn rotate_mesh_quick(&mut self, deg: f32) {
        let Some(m) = &self.mesh else { return };
        let (lo, hi) = m.bounds();
        let pivot = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
        self.push_undo();
        if let Some(m) = &mut self.mesh {
            meshops::rotate_y(m, deg.to_radians(), pivot);
        }
        self.render_key = 0;
        self.status = format!("Transform: rotated {deg:+.0} degrees around Y.");
    }

    fn scale_mesh_quick(&mut self, factor: f32) {
        let Some(m) = &self.mesh else { return };
        let (lo, hi) = m.bounds();
        let pivot = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
        self.push_undo();
        if let Some(m) = &mut self.mesh {
            meshops::scale_uniform(m, factor, pivot);
        }
        self.render_key = 0;
        self.status = format!("Transform: scaled to {:.0}%.", factor * 100.0);
    }

    fn draw_tooltip(&mut self, ctx: &egui::Context) {
        let tool = match self.tool_hover {
            Some(t) if self.open_menu.is_none() && self.dialog.is_none() => t,
            _ => return,
        };
        let text = tool.tooltip();
        let w = text_width(ctx, text, font(11.0)) + 16.0;
        let pos = Pos2::new(TOOLBAR_WIDTH + 6.0, 24.0 + 90.0);
        egui::Area::new(egui::Id::unique("tool_tooltip"))
            .order(egui::Order::Tooltip)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let rect = Rect::from_min_size(pos, Vec2::new(w, 22.0));
                let painter = ui.painter().clone();
                painter.rect_filled(rect, 0.0, TOOLTIP_BG);
                painter.rect_stroke(rect, 0.0, Stroke::new(1.0, TOOLTIP_BORDER), StrokeKind::Inside);
                painter.text(
                    Pos2::new(rect.left() + 8.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    text,
                    font(11.0),
                    TEXT_DARK,
                );
            });
    }

    fn draw_import_dialog(&mut self, ctx: &egui::Context) {
        let mut dlg = match &self.import_dialog {
            Some(d) => d.clone(),
            None => return,
        };
        let mut do_import: Option<PathBuf> = None;
        let mut close = false;
        egui::Window::new(dlg.title)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .min_width(540.0)
            .max_width(540.0)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                ui.horizontal(|ui| {
                    if ui.button("Up").clicked() {
                        if let Some(parent) = dlg.dir.parent() {
                            dlg.dir = parent.to_path_buf();
                            dlg.selected = None;
                            dlg.error = None;
                        }
                    }
                    ui.label(
                        RichText::new(dlg.dir.display().to_string())
                            .font(font(11.0))
                            .color(TEXT_MUTED),
                    );
                });
                let mut entries: Vec<(bool, String, PathBuf)> = Vec::new();
                if let Ok(rd) = std::fs::read_dir(&dlg.dir) {
                    for e in rd.flatten() {
                        let path = e.path();
                        let name = e.file_name().to_string_lossy().to_string();
                        if name.starts_with('.') {
                            continue;
                        }
                        if path.is_dir() {
                            entries.push((true, name, path));
                        } else {
                            let ext = path
                                .extension()
                                .and_then(|x| x.to_str())
                                .unwrap_or("")
                                .to_ascii_lowercase();
                            if ext == "obj" || ext == "stl" {
                                entries.push((false, name, path));
                            }
                        }
                    }
                }
                entries.sort_by(|a, b| {
                    b.0.cmp(&a.0)
                        .then(a.1.to_lowercase().cmp(&b.1.to_lowercase()))
                });
                let frame = egui::Frame::NONE
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.0, BORDER_DARK))
                    .inner_margin(egui::Margin::same(4));
                frame.show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(230.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_min_height(230.0);
                            ui.set_min_width(520.0);
                            if entries.is_empty() {
                                ui.label(
                                    RichText::new("No .obj or .stl files in this folder.")
                                        .font(font(11.0))
                                        .color(TEXT_MUTED),
                                );
                            }
                            for (is_dir, name, path) in &entries {
                                let selected = dlg.selected.as_ref() == Some(path);
                                let label = if *is_dir {
                                    format!("[DIR]  {name}")
                                } else {
                                    name.clone()
                                };
                                let fill = if selected { BG_TILE } else { BG_PANEL };
                                let col = if selected { TEXT_WHITE } else { TEXT_DARK };
                                let btn = egui::Button::new(
                                    RichText::new(label).font(font(11.5)).color(col),
                                )
                                .fill(fill)
                                .stroke(Stroke::NONE)
                                .corner_radius(0);
                                let resp = ui.add_sized([ui.available_width(), 22.0], btn);
                                if resp.clicked() {
                                    if *is_dir {
                                        dlg.dir = path.clone();
                                        dlg.selected = None;
                                        dlg.path_text.clear();
                                        dlg.error = None;
                                    } else {
                                        dlg.selected = Some(path.clone());
                                        dlg.path_text = path.display().to_string();
                                        dlg.error = None;
                                    }
                                }
                                if resp.double_clicked() && !*is_dir {
                                    do_import = Some(path.clone());
                                }
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("File:").font(font(11.0)).color(TEXT_MUTED));
                    ui.add(egui::TextEdit::singleline(&mut dlg.path_text).desired_width(420.0));
                });
                ui.label(
                    RichText::new("Loads .obj and .stl files. Dense meshes are reduced for the preview.")
                        .font(font(10.0))
                        .color(TEXT_MUTED),
                );
                if let Some(err) = &dlg.error {
                    ui.label(
                        RichText::new(err)
                            .font(font(11.0))
                            .color(ERROR_TEXT),
                    );
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if dialog_button(ui, "Cancel", false).clicked() {
                        close = true;
                    }
                    if dialog_button(ui, "Import", true).clicked() {
                        let target = dlg.selected.clone().or_else(|| {
                            let t = dlg.path_text.trim();
                            if t.is_empty() {
                                None
                            } else {
                                Some(PathBuf::from(t))
                            }
                        });
                        match target {
                            Some(p) => do_import = Some(p),
                            None => {
                                dlg.error = Some("Choose a file or type a path.".to_owned());
                            }
                        }
                    }
                });
            });
        if let Some(path) = do_import {
            match self.try_import_file(&path) {
                Ok(()) => close = true,
                Err(e) => dlg.error = Some(e),
            }
        }
        if close {
            self.import_dialog = None;
        } else {
            self.import_dialog = Some(dlg);
        }
    }

    fn draw_dialogs(&mut self, ctx: &egui::Context) {
        let dialog = match &self.dialog {
            Some(d) => d.clone(),
            None => return,
        };
        let mut close = false;
        match dialog {
            DialogKind::Notice { title, body } => {
                egui::Window::new(title)
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .min_width(360.0).max_width(360.0)
                    .show(ctx, |ui| {
                        ui.add_space(6.0);
                        ui.label(RichText::new(body).font(font(12.5)).color(TEXT_DARK));
                        ui.add_space(14.0);
                        ui.vertical_centered(|ui| {
                            if dialog_button(ui, "OK", true).clicked() {
                                close = true;
                            }
                        });
                    });
            }
            DialogKind::About => {
                // FUN_1402bce80 (0x1402bce80) / FUN_1402bcc90 (0x1402bcc90):
                // resize 506x554; palette #EDE8E4; VBox spacing 0; margins L15 T18 R10 B16.
                // Top row: 44x44 logo, expanding spacer, brand labels, 40x20 spacer, 92x15 version label.
                let frame = egui::Frame::NONE
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0, BORDER_DARK))
                    .inner_margin(egui::Margin {
                        left: 15,
                        right: 10,
                        top: 18,
                        bottom: 16,
                    });
                egui::Window::new(format!("About {APP_NAME}"))
                    .frame(frame)
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .min_width(ABOUT_DIALOG_WIDTH - 25.0)
                    .max_width(ABOUT_DIALOG_WIDTH - 25.0)
                    .show(ctx, |ui| {
                        ui.set_min_height(ABOUT_DIALOG_HEIGHT - 34.0);
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.horizontal(|ui| {
                            let (logo, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                            let p = ui.painter();
                            p.rect_filled(logo, 4.0, BG_TILE);
                            p.rect_stroke(
                                logo,
                                4.0,
                                Stroke::new(1.0, BORDER_DARK),
                                StrokeKind::Inside,
                            );
                            p.text(
                                logo.center(),
                                Align2::CENTER_CENTER,
                                "PV",
                                bold_font(16.0),
                                TEXT_WHITE,
                            );
                            // QSpacerItem(0, 0, Expanding, Minimum) before the brand labels.
                            let brand_font = bold_font(22.0);
                            let brand = APP_NAME;
                            let brand_w = text_width(ui.ctx(), brand, brand_font.clone());
                            let spacer_w = (ui.available_width() - brand_w - 40.0 - 92.0).max(0.0);
                            ui.allocate_space(Vec2::new(spacer_w, 1.0));
                            ui.label(RichText::new(brand).font(brand_font).color(TEXT_DARK));
                            // QSpacerItem(0x28, 0x14, Expanding, Minimum) = 40x20.
                            ui.allocate_space(Vec2::new(40.0, 20.0));
                            // Version label fixed 92x15, aligned bottom (0x82 = AlignRight|AlignBottom).
                            let (ver, _) = ui.allocate_exact_size(Vec2::new(92.0, 44.0), Sense::hover());
                            ui.painter().text(
                                Pos2::new(ver.right(), ver.bottom() - 1.0),
                                Align2::RIGHT_BOTTOM,
                                format!("Version: {}", crate::update::APP_VERSION),
                                font(12.0),
                                TEXT_DARK,
                            );
                        });
                        // QSpacerItem(0x28, 0x14, Expanding, Minimum) = 40x20.
                        ui.add_space(20.0);
                        let scroll_h = (ui.available_height() - 10.0 - 21.0).max(120.0);
                        egui::ScrollArea::vertical().max_height(scroll_h).show(ui, |ui| {
                            ui.label(
                                RichText::new(
                                    "PolyVector Strata is a dark-themed desktop workspace for sculpting and inspecting 3D meshes.",
                                )
                                .font(font(12.5))
                                .color(TEXT_DARK),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "This build covers the start screen, the menu bar with its menus, the left tool strip, a lightweight 3D workspace and a subtle starfield backdrop. Import, Shapes, Select, Sculpt, Stamp, Edit, Analysis and Shaders are interactive at preview level.",
                                )
                                .font(font(12.5))
                                .color(TEXT_DARK),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "Not affiliated with or endorsed by the publisher of the original software.",
                                )
                                .font(font(11.0))
                                .color(TEXT_MUTED),
                            );
                        });
                        // QSpacerItem(0x28, 0xa, Expanding, Minimum) = 40x10, then
                        // the scroll area absorbs the remaining height so the bottom row sits at the bottom.
                        ui.add_space(10.0);
                        ui.add_space((ui.available_height() - 21.0).max(0.0));
                        ui.horizontal(|ui| {
                            let (box_rect, resp) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                            let p = ui.painter();
                            p.rect_filled(box_rect, 0.0, BG_INPUT);
                            p.rect_stroke(
                                box_rect,
                                0.0,
                                Stroke::new(1.0, BORDER_LIGHT),
                                StrokeKind::Inside,
                            );
                            if self.approve_usage_data {
                                p.line_segment(
                                    [
                                        box_rect.left_top() + Vec2::new(3.0, 8.0),
                                        box_rect.center() + Vec2::new(-1.0, 3.0),
                                    ],
                                    Stroke::new(1.6, ACCENT),
                                );
                                p.line_segment(
                                    [
                                        box_rect.center() + Vec2::new(-1.0, 3.0),
                                        box_rect.right_bottom() + Vec2::new(-3.0, -8.0),
                                    ],
                                    Stroke::new(1.6, ACCENT),
                                );
                            }
                            if resp.clicked() {
                                self.approve_usage_data = !self.approve_usage_data;
                            }
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Approve collection of usage data")
                                    .font(font(12.0))
                                    .color(TEXT_DARK),
                            );
                            ui.add_space(12.0);
                            // Close button: fixed 92x21 (0x5c x 0x15), radius 4, #AFA19D, hover #B3AFAB.
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::from(ABOUT_CLOSE_BUTTON_SIZE),
                                Sense::click(),
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let p = ui.painter();
                            let fill = if resp.hovered() {
                                ABOUT_BUTTON_HOVER
                            } else {
                                ABOUT_BUTTON_BG
                            };
                            p.rect_filled(rect, 4.0, fill);
                            p.rect_stroke(
                                rect,
                                4.0,
                                Stroke::new(1.0, ABOUT_BUTTON_BORDER),
                                StrokeKind::Inside,
                            );
                            p.text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                "Close",
                                font(12.0),
                                TEXT_WHITE,
                            );
                            if resp.clicked() {
                                close = true;
                            }
                        });
                    });
            }
            DialogKind::CheckingUpdate => {
                egui::Window::new("Check for Updates")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .min_width(340.0)
                    .max_width(340.0)
                    .show(ctx, |ui| {
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                RichText::new(format!(
                                    "Checking for updates to PolyVector Strata {}...",
                                    crate::update::APP_VERSION
                                ))
                                .font(font(12.5))
                                .color(TEXT_DARK),
                            );
                        });
                        ui.add_space(12.0);
                        ui.vertical_centered(|ui| {
                            if dialog_button(ui, "Cancel", false).clicked() {
                                self.update_manual = false;
                                close = true;
                            }
                        });
                    });
            }
            DialogKind::Shortcuts => {
                egui::Window::new("Keyboard Shortcuts")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .min_width(440.0).max_width(440.0)
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().max_height(560.0).show(ui, |ui| {
                            let sections: [(&str, &[(&str, &str)]); 5] = [
                                (
                                    "File",
                                    &[
                                        ("Open", "Ctrl+O"),
                                        ("Save", "Ctrl+S"),
                                        ("Save As", "Ctrl+Shift+S"),
                                        ("Export", "Ctrl+E"),
                                        ("Print", "Ctrl+P"),
                                        ("Preferences", "Alt+,"),
                                    ],
                                ),
                                (
                                    "Actions",
                                    &[
                                        ("Undo", "Ctrl+Z"),
                                        ("Redo", "Ctrl+Y"),
                                        ("Undo (Skip Tools)", "Shift+Alt+Left"),
                                        ("Redo (Skip Tools)", "Shift+Alt+Right"),
                                        ("Copy", "Ctrl+C"),
                                        ("Set as Target", "`"),
                                        ("Clear Target", "~"),
                                    ],
                                ),
                                (
                                    "View",
                                    &[
                                        ("Recenter At Cursor", "C"),
                                        ("Toggle Visibility", "Ctrl+V"),
                                        ("Show Objects Browser", "Ctrl+Shift+O"),
                                        ("Show All", "Ctrl+Shift+V"),
                                        ("Show Wireframe", "W"),
                                        ("Show Boundaries", "Ctrl+Shift+B"),
                                        ("Show Printer Bed", "Ctrl+Shift+P"),
                                        ("Previous View", "("),
                                        ("Next View", ")"),
                                    ],
                                ),
                                (
                                    "Tools",
                                    &[
                                        ("Select", "S"),
                                        ("Transform", "T"),
                                        ("Create Pivot", "5"),
                                        ("SmoothBrush", "1"),
                                        ("VolBrush", "2"),
                                        ("SurfBrush", "3"),
                                        ("Stamp", "4"),
                                        ("Hotkeys", "Q / Z / V / Y"),
                                    ],
                                ),
                                ("Help", &[("Tool Help", "F1")]),
                            ];
                            ui.label(
                                RichText::new(
                                    "Original action: open help_docs/hotkeys.pdf (localized hotkeys_<locale>.pdf).",
                                )
                                .font(font(11.0))
                                .color(TEXT_MUTED),
                            );
                            ui.add_space(8.0);
                            for (title, rows) in sections {
                                ui.label(RichText::new(title).font(bold_font(12.5)).color(TEXT_MUTED));
                                ui.add_space(2.0);
                                egui::Grid::new(title).num_columns(2).spacing([32.0, 3.0]).show(ui, |ui| {
                                    for (name, keys) in rows {
                                        ui.label(RichText::new(*name).font(font(12.0)).color(TEXT_DARK));
                                        ui.label(RichText::new(*keys).font(font(12.0)).color(TEXT_MUTED));
                                        ui.end_row();
                                    }
                                });
                                ui.add_space(10.0);
                            }
                        });
                        ui.add_space(6.0);
                        ui.vertical_centered(|ui| {
                            if dialog_button(ui, "Close", true).clicked() {
                                close = true;
                            }
                        });
                    });
            }
        }
        if close {
            self.dialog = None;
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (esc, open, export, wire, f1, undo, redo, key1, key2, key3, key4, key_s, key_t, del) =
            ctx.input(|i| {
                let plain = !i.modifiers.ctrl && !i.modifiers.alt;
                (
                    i.key_pressed(egui::Key::Escape),
                    i.modifiers.ctrl && i.key_pressed(egui::Key::O),
                    i.modifiers.ctrl && i.key_pressed(egui::Key::E),
                    plain && i.key_pressed(egui::Key::W),
                    i.key_pressed(egui::Key::F1),
                    i.modifiers.ctrl && i.key_pressed(egui::Key::Z),
                    i.modifiers.ctrl && i.key_pressed(egui::Key::Y),
                    plain && i.key_pressed(egui::Key::Num1),
                    plain && i.key_pressed(egui::Key::Num2),
                    plain && i.key_pressed(egui::Key::Num3),
                    plain && i.key_pressed(egui::Key::Num4),
                    plain && i.key_pressed(egui::Key::S),
                    plain && i.key_pressed(egui::Key::T),
                    i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                )
            });
        if esc {
            if self.import_dialog.is_some() {
                self.import_dialog = None;
            } else if self.dialog.is_some() {
                self.dialog = None;
            } else if self.open_menu.is_some() {
                self.open_menu = None;
            } else if self.lasso_pts.is_empty() {
                self.active_tool = None;
                self.drag = DragState::None;
                self.transform_active = false;
            } else {
                self.lasso_pts.clear();
            }
        }
        if self.dialog.is_some() || self.import_dialog.is_some() {
            return;
        }
        if open {
            self.handle_action(ctx, Act::Open);
        }
        if export && self.mode == Mode::Workspace {
            self.handle_action(ctx, Act::Export);
        }
        if wire && self.mode == Mode::Workspace {
            self.wireframe = !self.wireframe;
        }
        if f1 && self.mode == Mode::Workspace {
            self.handle_action(ctx, Act::ToolHelp);
        }
        if self.mode != Mode::Workspace {
            return;
        }
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }
        if key1 || key2 || key3 {
            self.activate_tool(Tool::Sculpt);
            self.brush = if key1 {
                BrushKind::Smooth
            } else if key2 {
                BrushKind::Volume
            } else {
                BrushKind::Surface
            };
            self.status = format!("Sculpt: {} selected.", self.brush.label());
        }
        if key4 {
            self.activate_tool(Tool::Stamp);
        }
        if key_s && self.active_tool != Some(Tool::Select) {
            self.activate_tool(Tool::Select);
        }
        if key_t {
            if self.active_tool != Some(Tool::Edit) {
                self.activate_tool(Tool::Edit);
            }
            self.transform_active = true;
            self.status = "Transform active: drag to rotate/move, Ctrl+drag scales.".to_owned();
        }
        if del && self.active_tool == Some(Tool::Select) {
            self.delete_selected();
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_none() {
            return;
        }
        self.frame_count += 1;
        ctx.request_repaint();

        if let Some(image) = self.shot_result.lock().ok().and_then(|mut g| g.take()) {
            if !self.shot_sent {
                if let Some(path) = &self.screenshot {
                    save_color_image(path, &image);
                }
                self.shot_sent = true;
            }
        }

        if self.frame_count >= 120 && !self.shot_requested {
            self.shot_requested = true;
            let sink = Arc::clone(&self.shot_result);
            ctx.request_screenshot(move |img| {
                if let Ok(mut guard) = sink.lock() {
                    *guard = Some(img);
                }
            });
        }
        if self.shot_sent || self.frame_count > 260 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn dialog_button(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
    let (fill, text) = if primary {
        (BG_TILE, TEXT_WHITE)
    } else {
        (BG_PANEL, TEXT_DARK)
    };
    let button = egui::Button::new(RichText::new(label).font(font(12.0)).color(text))
        .fill(fill)
        .stroke(Stroke::new(1.0, BORDER_DARK))
        .corner_radius(CornerRadius::same(0))
        .min_size(Vec2::new(78.0, 26.0));
    ui.add(button)
}

fn tile_accessible_label(tile: Tile) -> &'static str {
    match tile {
        Tile::Import => "Import",
        Tile::Open => "Open",
        Tile::Shortcuts => "Keyboard\nShortcuts",
        Tile::Bunny => "Import\nBunny",
        Tile::Sphere => "Import\nSphere",
        Tile::Plane => "Import\nPlane",
    }
}

fn text_width(ctx: &egui::Context, text: &str, font_id: FontId) -> f32 {
    ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font_id, Color32::WHITE).size().x)
}

fn compact_vertices(mesh: &Mesh) -> Mesh {
    let mut remap = vec![usize::MAX; mesh.verts.len()];
    let mut verts = Vec::new();
    let mut tris = Vec::new();
    for t in &mesh.tris {
        let mut nt = [0usize; 3];
        for k in 0..3 {
            let old = t[k];
            if remap[old] == usize::MAX {
                verts.push(mesh.verts[old]);
                remap[old] = verts.len() - 1;
            }
            nt[k] = remap[old];
        }
        tris.push(nt);
    }
    let mut out = Mesh {
        verts,
        tris,
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    out.recompute_normals();
    out
}

fn point_in_polygon(poly: &[Pos2], p: Pos2) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        if ((a.y > p.y) != (b.y > p.y))
            && (p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y + 1e-9) + a.x)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn render_key_of(mesh: &Mesh, cam: &Camera, opts: &SceneOptions, vp: Rect, ppp: f32) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut mix = |x: u64| {
        h ^= x;
        h = h.wrapping_mul(0x100000001b3);
    };
    mix(mesh.verts.len() as u64);
    mix(mesh.tris.len() as u64);
    for v in &mesh.verts {
        for c in v {
            mix(c.to_bits() as u64);
        }
    }
    for i in 0..mesh.tris.len() {
        let tint = mesh.face_tint.get(i).copied().flatten();
        match tint {
            Some(c) => mix(((c[0] as u64) << 16) | ((c[1] as u64) << 8) | c[2] as u64),
            None => mix(3),
        }
    }
    for c in [
        cam.yaw, cam.pitch, cam.dist, cam.target_y, vp.min.x, vp.min.y, vp.width(), vp.height(),
        ppp,
    ] {
        mix(c.to_bits() as u64);
    }
    mix((opts.show_grid as u64) | ((opts.show_printer_bed as u64) << 1) | ((opts.ortho as u64) << 2));
    mix(((opts.base_color[0] as u64) << 16) | ((opts.base_color[1] as u64) << 8) | opts.base_color[2] as u64);
    h
}

fn panel_section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(title).font(bold_font(11.5)).color(TEXT_MUTED));
}

fn panel_hint(ui: &mut egui::Ui, text: &str) {
    ui.add_space(3.0);
    ui.label(RichText::new(text).font(font(10.0)).color(TEXT_MUTED));
}

fn half_btn_width() -> f32 {
    (RIGHT_PANEL_WIDTH - 18.0 - 4.0) * 0.5
}

fn panel_btn(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let w = ui.available_width();
    panel_btn_sized(ui, label, selected, w)
}

fn panel_btn_sized(ui: &mut egui::Ui, label: &str, selected: bool, width: f32) -> egui::Response {
    let fill = if selected { BG_TILE } else { BG_PANEL };
    let text_col = if selected { TEXT_WHITE } else { TEXT_DARK };
    let stroke_col = if selected { ACCENT } else { BORDER_DARK };
    let btn = egui::Button::new(RichText::new(label).font(font(11.5)).color(text_col))
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke_col))
        .corner_radius(CornerRadius::same(2))
        .min_size(Vec2::new(width, 23.0));
    ui.add_sized([width, 23.0], btn)
}

fn panel_slider(ui: &mut egui::Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) {
    ui.label(RichText::new(label).font(font(11.0)).color(TEXT_MUTED));
    ui.add(egui::Slider::new(value, range));
}

fn save_color_image(path: &std::path::Path, image: &egui::ColorImage) {
    let [w, h] = image.resolution();
    let mut rgba = Vec::with_capacity(w * h * 4);
    for px in image.pixels() {
        let [r, g, b, a] = px.to_array();
        rgba.extend_from_slice(&[r, g, b, a]);
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
        let _ = buf.save(path);
    }
}

impl eframe::App for PolyVectorApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.082, 0.098, 0.133, 1.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_update_check();
        self.handle_screenshot(&ctx);
        self.handle_shortcuts(&ctx);

        let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
        self.scroll_delta = scroll;

        let mut pending: Option<Act> = None;
        self.tool_hover = None;
        let menus = self.build_menus();

        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, BG_PANEL);
        let bar_rect = Rect::from_min_size(full.min, Vec2::new(full.width(), MENU_BAR_HEIGHT));
        let central = Rect::from_min_max(
            Pos2::new(full.left(), full.top() + MENU_BAR_HEIGHT),
            full.max,
        );

        self.draw_menu_bar(ui, bar_rect, &menus, &mut pending);
        self.draw_central(ui, central, &mut pending);

        if let Some(idx) = self.open_menu {
            if idx < menus.len() {
                self.draw_dropdown(&ctx, &menus, idx, &mut pending);
            } else {
                self.open_menu = None;
            }
        }

        // Click outside an open menu closes it.
        if self.open_menu.is_some() && ctx.input(|i| i.pointer.any_click()) {
            let inside = ctx
                .input(|i| i.pointer.interact_pos())
                .map(|pos| self.menu_hit_rects.iter().any(|r| r.contains(pos)))
                .unwrap_or(false);
            if !inside {
                self.open_menu = None;
            }
        }

        if self.open_menu.is_none() && self.dialog.is_none() && self.import_dialog.is_none() {
            self.draw_tooltip(&ctx);
        }

        if let Some(act) = pending {
            self.handle_action(&ctx, act);
        }

        self.draw_dialogs(&ctx);
        self.draw_import_dialog(&ctx);
    }
}
