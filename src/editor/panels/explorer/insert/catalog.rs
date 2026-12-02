use std::collections::HashSet;

const CATEGORIES: &[(&str, &[&str])] = &[
    (
        "Parts",
        &[
            "Part",
            "MeshPart",
            "WedgePart",
            "CornerWedgePart",
            "TrussPart",
            "SpawnLocation",
            "Seat",
            "VehicleSeat",
        ],
    ),
    (
        "Organization",
        &["Model", "Folder", "Configuration", "Actor", "WorldModel"],
    ),
    ("Scripts", &["Script", "LocalScript", "ModuleScript"]),
    (
        "Communication",
        &[
            "RemoteEvent",
            "RemoteFunction",
            "UnreliableRemoteEvent",
            "BindableEvent",
            "BindableFunction",
        ],
    ),
    (
        "Values",
        &[
            "BoolValue",
            "BrickColorValue",
            "CFrameValue",
            "Color3Value",
            "IntValue",
            "NumberValue",
            "ObjectValue",
            "RayValue",
            "StringValue",
            "Vector3Value",
        ],
    ),
    (
        "Effects",
        &[
            "PointLight",
            "SpotLight",
            "SurfaceLight",
            "ParticleEmitter",
            "Beam",
            "Trail",
            "Highlight",
            "Fire",
            "Smoke",
            "Sparkles",
            "Explosion",
        ],
    ),
    (
        "Environment",
        &[
            "Atmosphere",
            "Sky",
            "Clouds",
            "BloomEffect",
            "BlurEffect",
            "ColorCorrectionEffect",
            "DepthOfFieldEffect",
            "SunRaysEffect",
            "MaterialVariant",
        ],
    ),
    (
        "Constraints",
        &[
            "Attachment",
            "Bone",
            "WeldConstraint",
            "Weld",
            "Motor6D",
            "RigidConstraint",
            "NoCollisionConstraint",
            "HingeConstraint",
            "BallSocketConstraint",
            "RopeConstraint",
            "RodConstraint",
            "SpringConstraint",
            "PrismaticConstraint",
            "CylindricalConstraint",
            "PlaneConstraint",
            "UniversalConstraint",
            "TorsionSpringConstraint",
        ],
    ),
    (
        "Movers",
        &[
            "AlignPosition",
            "AlignOrientation",
            "LinearVelocity",
            "AngularVelocity",
            "VectorForce",
            "LineForce",
            "Torque",
        ],
    ),
    (
        "Interaction",
        &[
            "ClickDetector",
            "ProximityPrompt",
            "DragDetector",
            "Tool",
            "Dialog",
            "DialogChoice",
        ],
    ),
    (
        "Appearance",
        &[
            "Decal",
            "Texture",
            "SurfaceAppearance",
            "SpecialMesh",
            "Shirt",
            "Pants",
            "ShirtGraphic",
            "BodyColors",
            "Accessory",
        ],
    ),
    (
        "Characters",
        &[
            "Humanoid",
            "HumanoidDescription",
            "Animation",
            "Animator",
            "AnimationController",
        ],
    ),
    (
        "Sound",
        &[
            "Sound",
            "SoundGroup",
            "ChorusSoundEffect",
            "CompressorSoundEffect",
            "DistortionSoundEffect",
            "EchoSoundEffect",
            "EqualizerSoundEffect",
            "FlangeSoundEffect",
            "PitchShiftSoundEffect",
            "ReverbSoundEffect",
            "TremoloSoundEffect",
        ],
    ),
    (
        "UI",
        &[
            "ScreenGui",
            "SurfaceGui",
            "BillboardGui,Frame",
            "ScrollingFrame",
            "CanvasGroup",
            "TextLabel",
            "TextButton",
            "TextBox",
            "ImageLabel",
            "ImageButton",
            "ViewportFrame",
            "VideoFrame,UICorner",
            "UIStroke",
            "UIGradient",
            "UIPadding",
            "UIScale",
            "UIAspectRatioConstraint",
            "UISizeConstraint",
            "UITextSizeConstraint",
            "UIFlexItem",
            "UIDragDetector",
            "UIListLayout",
            "UIGridLayout",
            "UITableLayout",
            "UIPageLayout",
        ],
    ),
    ("Gameplay", &["Team", "Camera"]),
];

pub const OTHER: &str = "Other";

pub struct Category {
    pub name: &'static str,
    pub classes: Vec<Box<str>>,
}

pub struct Catalog {
    // Curated categories first, then everything else creatable under "Other".
    pub categories: Vec<Category>,
}

impl Catalog {
    pub fn new(reflection: &ree::Reflection) -> Self {
        let creatable: HashSet<&str> = reflection
            .all_classes()
            .filter(|class| class.creatable)
            .map(|class| &*class.name)
            .collect();

        let mut listed: HashSet<&str> = HashSet::new();
        let mut categories: Vec<Category> = CATEGORIES
            .iter()
            .map(|&(name, classes)| Category {
                name,
                classes: classes
                    .iter()
                    .filter(|class| creatable.contains(*class) && listed.insert(**class))
                    .map(|&class| class.into())
                    .collect(),
            })
            .filter(|category| !category.classes.is_empty())
            .collect();

        let mut other: Vec<Box<str>> = creatable
            .iter()
            .filter(|class| !listed.contains(*class))
            .map(|&class| class.into())
            .collect();
        other.sort_unstable();
        categories.push(Category {
            name: OTHER,
            classes: other,
        });

        Self { categories }
    }

    pub fn all(&self) -> impl Iterator<Item = (&'static str, &str)> {
        self.categories.iter().flat_map(|category| {
            category
                .classes
                .iter()
                .map(move |class| (category.name, &**class))
        })
    }
}
