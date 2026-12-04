use crate::Place;
use rbx_dom_weak::types::Variant;

pub trait DataType: Sized {
    fn from_value(value: &ree::Value) -> Option<Self>;
    fn into_value(self) -> ree::Value;

    fn get(place: &Place, id: ree::InstanceId, property: &str) -> Option<Self> {
        let name = place.reflection().name_id(property)?;
        Self::from_value(&place.get(id, name)?)
    }

    fn set(self, place: &Place, id: ree::InstanceId, property: &str) -> anyhow::Result<()> {
        let name = place
            .reflection()
            .name_id(property)
            .ok_or_else(|| anyhow::anyhow!("no {property} property"))?;
        place.set(id, name, self.into_value())
    }
}

impl DataType for f64 {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Number(self)
    }
}

impl DataType for bool {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Bool(self)
    }
}

impl DataType for String {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::String(s) => Some(s.to_str_lossy().to_string()),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::String(self.as_str().into())
    }
}

impl DataType for rbx_dom_weak::types::Vector3 {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Vector3(v) => Some(*v),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Vector3(self)
    }
}

impl DataType for rbx_dom_weak::types::Color3 {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Color3(c) => Some(*c),
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Color3(self)
    }
}

impl DataType for rbx_dom_weak::types::CFrame {
    fn from_value(value: &ree::Value) -> Option<Self> {
        match value {
            ree::Value::Dom(variant) => match &**variant {
                Variant::CFrame(cf) => Some(*cf),
                _ => None,
            },
            _ => None,
        }
    }

    fn into_value(self) -> ree::Value {
        ree::Value::Dom(Variant::CFrame(self).into())
    }
}
