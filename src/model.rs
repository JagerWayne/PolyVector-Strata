#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Import,
    Shapes,
    Select,
    Sculpt,
    Stamp,
    Edit,
    Analysis,
    Shaders,
    Export,
    Print,
}

impl Tool {
    pub const ALL: [Tool; 10] = [
        Tool::Import,
        Tool::Shapes,
        Tool::Select,
        Tool::Sculpt,
        Tool::Stamp,
        Tool::Edit,
        Tool::Analysis,
        Tool::Shaders,
        Tool::Export,
        Tool::Print,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tool::Import => "Import",
            Tool::Shapes => "Shapes",
            Tool::Select => "Select",
            Tool::Sculpt => "Sculpt",
            Tool::Stamp => "Stamp",
            Tool::Edit => "Edit",
            Tool::Analysis => "Analysis",
            Tool::Shaders => "Shaders",
            Tool::Export => "Export",
            Tool::Print => "Print",
        }
    }

    // Toolbar tooltips passed to FUN_1402b95a0 by FUN_140395d30 (Print is "3D Print").
    pub fn tooltip(self) -> &'static str {
        match self {
            Tool::Print => "3D Print",
            other => other.label(),
        }
    }

    // Placeholder descriptions for the uncaptured right tool panel.
    pub fn description(self) -> &'static str {
        match self {
            Tool::Import => "Import a file",
            Tool::Shapes => "Drag and drop parts onto your model",
            Tool::Select => "Select faces of the mesh",
            Tool::Sculpt => "Sculpt the surface with dynamic mesh refinement",
            Tool::Stamp => "Stamp detail onto the surface",
            Tool::Edit => "Edit the mesh topology and shape",
            Tool::Analysis => "Analyze and repair mesh properties",
            Tool::Shaders => "Change the material of the model",
            Tool::Export => "Export the current mesh",
            Tool::Print => "3D-Print the current scene",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Import,
    Open,
    Shortcuts,
    Bunny,
    Sphere,
    Plane,
}

impl Tile {
    pub const GRID: [[Tile; 3]; 2] = [
        [Tile::Import, Tile::Open, Tile::Shortcuts],
        [Tile::Bunny, Tile::Sphere, Tile::Plane],
    ];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModelKind {
    Sphere,
    Plane,
    Bunny,
}

impl ModelKind {
    pub fn label(self) -> &'static str {
        match self {
            ModelKind::Sphere => "Sphere",
            ModelKind::Plane => "Plane",
            ModelKind::Bunny => "Bunny",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PartKind {
    Sphere,
    Box,
    Cylinder,
    Cone,
    Torus,
    Star,
    Arrow,
    Disc,
    Hexagon,
    Square,
    Triangle,
}

impl PartKind {
    pub const ALL: [PartKind; 11] = [
        PartKind::Sphere,
        PartKind::Box,
        PartKind::Cylinder,
        PartKind::Cone,
        PartKind::Torus,
        PartKind::Star,
        PartKind::Arrow,
        PartKind::Disc,
        PartKind::Hexagon,
        PartKind::Square,
        PartKind::Triangle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PartKind::Sphere => "Sphere",
            PartKind::Box => "Box",
            PartKind::Cylinder => "Cylinder",
            PartKind::Cone => "Cone",
            PartKind::Torus => "Torus",
            PartKind::Star => "Star",
            PartKind::Arrow => "Arrow",
            PartKind::Disc => "Disc",
            PartKind::Hexagon => "Hexagon",
            PartKind::Square => "Square",
            PartKind::Triangle => "Triangle",
        }
    }
}

// Sculpt brush selector from FUN_14031f250 ("SmoothBrush/1", "VolBrush/2", "SurfBrush/3", "Stamp/4").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BrushKind {
    Smooth,
    Volume,
    Surface,
}

impl BrushKind {
    pub const ALL: [BrushKind; 3] = [BrushKind::Smooth, BrushKind::Volume, BrushKind::Surface];

    pub fn label(self) -> &'static str {
        match self {
            BrushKind::Smooth => "SmoothBrush",
            BrushKind::Volume => "VolBrush",
            BrushKind::Surface => "SurfBrush",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            BrushKind::Smooth => "1",
            BrushKind::Volume => "2",
            BrushKind::Surface => "3",
        }
    }
}

// Edit tool panel entries in the exact order read from FUN_140375320.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditOp {
    Mirror,
    Duplicate,
    Transform,
    Align,
    CreatePivot,
    PlaneCut,
    Combine,
    BooleanUnion,
    BooleanDifference,
    BooleanIntersection,
    CloseCracks,
    GenerateFaceGroups,
    MakeSolid,
    Hollow,
    MakePattern,
    SeparateShells,
    AddTube,
    Unwrap,
    GenerateComplex,
    FilterComplex,
    SplitComplex,
}

impl EditOp {
    pub const ALL: [EditOp; 21] = [
        EditOp::Mirror,
        EditOp::Duplicate,
        EditOp::Transform,
        EditOp::Align,
        EditOp::CreatePivot,
        EditOp::PlaneCut,
        EditOp::Combine,
        EditOp::BooleanUnion,
        EditOp::BooleanDifference,
        EditOp::BooleanIntersection,
        EditOp::CloseCracks,
        EditOp::GenerateFaceGroups,
        EditOp::MakeSolid,
        EditOp::Hollow,
        EditOp::MakePattern,
        EditOp::SeparateShells,
        EditOp::AddTube,
        EditOp::Unwrap,
        EditOp::GenerateComplex,
        EditOp::FilterComplex,
        EditOp::SplitComplex,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EditOp::Mirror => "Mirror",
            EditOp::Duplicate => "Duplicate",
            EditOp::Transform => "Transform",
            EditOp::Align => "Align",
            EditOp::CreatePivot => "Create Pivot",
            EditOp::PlaneCut => "Plane Cut",
            EditOp::Combine => "Combine",
            EditOp::BooleanUnion => "Boolean Union",
            EditOp::BooleanDifference => "Boolean Difference",
            EditOp::BooleanIntersection => "Boolean Intersection",
            EditOp::CloseCracks => "Close Cracks",
            EditOp::GenerateFaceGroups => "Generate Face Groups",
            EditOp::MakeSolid => "Make Solid",
            EditOp::Hollow => "Hollow",
            EditOp::MakePattern => "Make Pattern",
            EditOp::SeparateShells => "Separate Shells",
            EditOp::AddTube => "Add Tube",
            EditOp::Unwrap => "Unwrap",
            EditOp::GenerateComplex => "Generate Complex",
            EditOp::FilterComplex => "Filter Complex",
            EditOp::SplitComplex => "Split Complex",
        }
    }
}

// Analysis tool panel entries in the exact order read from FUN_140370710.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnalysisKind {
    Inspector,
    UnitsDimensions,
    Measure,
    MeshQuery,
    Deviation,
    Clearance,
    Thickness,
    Strength,
    Stability,
    Orientation,
    LayoutPacking,
    Overhangs,
    Slicing,
}

impl AnalysisKind {
    pub const ALL: [AnalysisKind; 13] = [
        AnalysisKind::Inspector,
        AnalysisKind::UnitsDimensions,
        AnalysisKind::Measure,
        AnalysisKind::MeshQuery,
        AnalysisKind::Deviation,
        AnalysisKind::Clearance,
        AnalysisKind::Thickness,
        AnalysisKind::Strength,
        AnalysisKind::Stability,
        AnalysisKind::Orientation,
        AnalysisKind::LayoutPacking,
        AnalysisKind::Overhangs,
        AnalysisKind::Slicing,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AnalysisKind::Inspector => "Inspector",
            AnalysisKind::UnitsDimensions => "Units/Dimensions",
            AnalysisKind::Measure => "Measure",
            AnalysisKind::MeshQuery => "Mesh Query",
            AnalysisKind::Deviation => "Deviation",
            AnalysisKind::Clearance => "Clearance",
            AnalysisKind::Thickness => "Thickness",
            AnalysisKind::Strength => "Strength",
            AnalysisKind::Stability => "Stability",
            AnalysisKind::Orientation => "Orientation",
            AnalysisKind::LayoutPacking => "Layout/Packing",
            AnalysisKind::Overhangs => "Overhangs",
            AnalysisKind::Slicing => "Slicing",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StampShape {
    Arrow,
    Disc,
    Hexagon,
    Polygon1,
    Square,
    Star,
    Triangle,
}

impl StampShape {
    pub const ALL: [StampShape; 7] = [
        StampShape::Arrow,
        StampShape::Disc,
        StampShape::Hexagon,
        StampShape::Polygon1,
        StampShape::Square,
        StampShape::Star,
        StampShape::Triangle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StampShape::Arrow => "arrow",
            StampShape::Disc => "disc",
            StampShape::Hexagon => "hexagon",
            StampShape::Polygon1 => "polygon1",
            StampShape::Square => "square",
            StampShape::Star => "star",
            StampShape::Triangle => "triangle",
        }
    }
}
