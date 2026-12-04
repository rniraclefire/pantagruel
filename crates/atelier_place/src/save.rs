use crate::Place;
use std::{collections::HashMap, path::Path};

impl Place {
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let dom = self.to_weak_dom();
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        rbx_binary::to_writer(file, &dom, dom.root().children())?;
        Ok(())
    }

    pub fn to_weak_dom(&self) -> rbx_dom_weak::WeakDom {
        let mut weak = rbx_dom_weak::WeakDom::new(rbx_dom_weak::InstanceBuilder::new("DataModel"));
        let copies = self.copy_tree(&mut weak, self.world().game);

        for (&id, &copy) in &copies {
            if let Some(target) = weak.get_by_ref_mut(copy) {
                self.copy_properties(&copies, id, target);
            }
        }

        weak
    }

    fn copy_tree(
        &self,
        weak: &mut rbx_dom_weak::WeakDom,
        root: ree::InstanceId,
    ) -> HashMap<ree::InstanceId, rbx_dom_weak::types::Ref> {
        let dom = self.dom();
        let reflection = self.reflection();
        let mut copies = HashMap::new();
        let mut stack: Vec<_> = dom
            .children_of(root)
            .iter()
            .rev()
            .map(|&id| (id, weak.root_ref()))
            .collect();

        while let Some((id, parent)) = stack.pop() {
            let Some(node) = dom.get(id) else {
                continue;
            };
            let copy = weak.insert(
                parent,
                rbx_dom_weak::InstanceBuilder::new(&reflection.class(node.class).name.to_string())
                    .with_name(node.name.to_str_lossy()),
            );
            copies.insert(id, copy);
            stack.extend(node.children.iter().rev().map(|&child| (child, copy)));
        }

        copies
    }

    fn copy_properties(
        &self,
        copies: &HashMap<ree::InstanceId, rbx_dom_weak::types::Ref>,
        id: ree::InstanceId,
        target: &mut rbx_dom_weak::Instance,
    ) {
        let dom = self.dom();
        let reflection = self.reflection();
        let class = &reflection.class(dom.class_of(id)).name;
        let resolve = |other: ree::InstanceId| copies.get(&other).copied();

        for (property, data_type) in ree::record::encode::serialized_properties(class) {
            if property == "Name" {
                continue;
            }
            let Some(value) = reflection
                .name_id(&property)
                .and_then(|name| dom.raw_get(id, name))
            else {
                continue;
            };
            if let Some(variant) =
                ree::record::encode::to_variant(self.engine(), value, data_type, &resolve)
            {
                target.properties.insert(property.as_ref().into(), variant);
            }
        }

        let Some(unmodeled) = &dom.at(id).cold().unmodeled else {
            return;
        };

        for (name, variant) in unmodeled.iter() {
            target.properties.insert(name.into(), variant);
        }
    }
}
