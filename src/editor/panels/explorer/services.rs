pub const VISIBLE_SERVICES: &[&str] = &[
    "Workspace",
    "Players",
    "Lighting",
    "MaterialService",
    "ReplicatedFirst",
    "ReplicatedStorage",
    "ServerScriptService",
    "ServerStorage",
    "StarterGui",
    "StarterPack",
    "StarterPlayer",
    "Teams",
    "SoundService",
    "TextChatService",
];

pub fn services<'a>(
    dom: &'a ree::Dom,
    reflection: &'a ree::reflection::Reflection,
    game: ree::InstanceId,
) -> impl Iterator<Item = ree::InstanceId> + 'a {
    VISIBLE_SERVICES
        .iter()
        .filter_map(|name| reflection.class_id(name))
        .filter_map(move |class| dom.find_child_of_class(game, class))
}
