use super::property::Property;
use crate::Editor;
use std::collections::HashSet;

pub struct Collection {
    pub category: String,
    pub properties: Vec<Property>,
}

pub fn collect(editor: &mut Editor, id: ree::InstanceId) -> Vec<Collection> {
    let reflection = editor.place.reflection();
    let mut entries: Vec<Collection> = Vec::new();
    let mut seen = HashSet::new();

    for class in reflection.class_chain(editor.place.class_id(id)) {
        for info in reflection.own_properties(class) {
            if !seen.insert(info.name) || info.is_deprecated() || !info.permits.allows("Read") {
                continue;
            }

            let Some(category) = info.category() else {
                continue;
            };

            let label = reflection.name(info.name);
            let instance_ref_class = (info.script_type == ree::reflection::ScriptType::Instance)
                .then(|| {
                    info.instance_type
                        .clone()
                        .unwrap_or_else(|| "Instance".into())
                });

            let value = match editor.place.get(id, info.name) {
                Some(value) => value,
                None if instance_ref_class.is_some() => ree::Value::Nil,
                None => continue,
            };

            let index = match entries.iter().position(|other| other.category == category) {
                Some(index) => index,
                None => {
                    entries.push(Collection {
                        category: category.to_owned(),
                        properties: vec![],
                    });
                    entries.len() - 1
                }
            };

            entries[index].properties.push(Property {
                label: label.to_owned(),
                name: info.name,
                value,
                read_only: info.read_only || !info.permits.allows("Write"),
                instance_ref_class,
            });
        }
    }

    for category in &mut entries {
        category
            .properties
            .sort_by(|lhs, rhs| lhs.label.cmp(&rhs.label));
    }

    entries
}
