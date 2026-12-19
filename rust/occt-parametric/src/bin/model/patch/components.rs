//! Guarded supplier-component replacement and parts-list evidence.
use super::*;

pub(super) fn add_family(
    model: &mut ModelDocument,
    definition: &FamilyDefinition,
) -> Result<(), Failure> {
    if model.family.id == definition.id
        || model
            .additional_families
            .iter()
            .any(|family| family.id == definition.id)
    {
        return Err(failure(
            "conflict",
            format!("family '{}' already exists", definition.id),
        ));
    }
    model.additional_families.push(definition.clone());
    Ok(())
}

pub(super) fn replace(model: &mut ModelDocument, change: &Change) -> Result<(), Failure> {
    let Change::ReplaceComponent {
        instance,
        expected,
        family,
        datum_map,
        overrides,
    } = change
    else {
        unreachable!("dispatched component replacement");
    };
    let index = model
        .instances
        .iter()
        .position(|node| node.id() == instance)
        .ok_or_else(|| {
            failure(
                "conflict",
                format!("expected component '{instance}' is missing"),
            )
        })?;
    if &model.instances[index] != expected.as_ref() {
        return Err(failure(
            "conflict",
            format!("component '{instance}' differs from expected snapshot"),
        ));
    }
    let InstanceNode::Base {
        family: old_family, ..
    } = expected.as_ref()
    else {
        return Err(failure(
            "component",
            format!("component '{instance}' must be an independent base instance"),
        ));
    };
    if model
        .instances
        .iter()
        .any(|node| matches!(node, InstanceNode::Clone { source, .. } if source == instance))
    {
        return Err(failure(
            "component",
            format!("component '{instance}' is the source of linked instances"),
        ));
    }
    let prior_id = old_family.as_deref().unwrap_or(&model.family.id);
    if prior_id == family {
        return Err(failure(
            "component",
            "select a different replacement family",
        ));
    }
    let definitions = || std::iter::once(&model.family).chain(&model.additional_families);
    let prior = definitions()
        .find(|entry| entry.id == prior_id)
        .ok_or_else(|| failure("component", format!("unknown source family '{prior_id}'")))?;
    let replacement = definitions()
        .find(|entry| entry.id == *family)
        .ok_or_else(|| {
            failure(
                "component",
                format!("unknown replacement family '{family}'"),
            )
        })?;
    for (before, after) in datum_map {
        let source = prior
            .datums
            .iter()
            .find(|entry| entry.id == *before)
            .ok_or_else(|| {
                failure(
                    "component",
                    format!("unknown source datum '{before}' for '{instance}'"),
                )
            })?;
        let target = replacement
            .datums
            .iter()
            .find(|entry| entry.id == *after)
            .ok_or_else(|| {
                failure(
                    "component",
                    format!("unknown replacement datum '{after}' for '{instance}'"),
                )
            })?;
        let category = |kind: &DatumKind| {
            if matches!(kind, DatumKind::Point { .. }) {
                "point"
            } else if kind.is_plane() {
                "plane"
            } else {
                "axis"
            }
        };
        if category(&source.kind) != category(&target.kind) {
            return Err(failure(
                "component",
                format!("datum '{before}' and its replacement '{after}' have different types"),
            ));
        }
    }
    let old_names: HashSet<_> = prior.datums.iter().map(|datum| datum.id.as_str()).collect();
    let new_names: HashSet<_> = replacement
        .datums
        .iter()
        .map(|datum| datum.id.as_str())
        .collect();
    let map_endpoints = |consumer: &str,
                         first: &mut DatumRef,
                         second: &mut DatumRef|
     -> Result<(), Failure> {
        for endpoint in [first, second] {
            if endpoint.instance != *instance {
                continue;
            }
            if let Some(target) = datum_map.get(&endpoint.datum) {
                endpoint.datum.clone_from(target);
            } else if old_names.contains(endpoint.datum.as_str())
                || !new_names.contains(endpoint.datum.as_str())
            {
                return Err(failure(
                    "component",
                    format!(
                        "component '{instance}' needs a mapping for datum '{}' used by '{consumer}'",
                        endpoint.datum
                    ),
                ));
            }
        }
        Ok(())
    };
    let target_family = (model.family.id != *family).then(|| family.clone());
    let InstanceNode::Base {
        family,
        overrides: parameters,
        ..
    } = &mut model.instances[index]
    else {
        unreachable!("guarded base component");
    };
    *family = target_family;
    if let Some(overrides) = overrides {
        parameters.clone_from(overrides);
    }
    for relationship in model.assembly.relationships.iter_mut().chain(
        model
            .assembly
            .configurations
            .iter_mut()
            .flat_map(|configuration| configuration.relationships.values_mut().flatten()),
    ) {
        map_endpoints(
            &relationship.id,
            &mut relationship.first,
            &mut relationship.second,
        )?;
    }
    for requirement in &mut model.assembly.requirements {
        if let AssemblyVerificationRule::DatumClearance { first, second, .. } =
            &mut requirement.rule
        {
            map_endpoints(&requirement.id, first, second)?;
        }
    }
    Ok(())
}

pub(super) struct Replacements<'a> {
    pub original: &'a ModelDocument,
    pub instances: HashSet<&'a str>,
}

impl<'a> Replacements<'a> {
    pub(super) fn from_changes(original: &'a ModelDocument, changes: &'a [Change]) -> Option<Self> {
        let instances: HashSet<_> = changes
            .iter()
            .filter_map(|change| match change {
                Change::ReplaceComponent { instance, .. } => Some(instance.as_str()),
                _ => None,
            })
            .collect();
        (!instances.is_empty()).then_some(Self {
            original,
            instances,
        })
    }

    pub(super) fn bom_changes(
        &self,
        drawing: &DrawingDefinition,
        configured: &InstanceGraph<'_>,
        session: &Session,
        after: &[PartsListItem],
    ) -> Result<Value, Failure> {
        let mut original = self
            .original
            .instance_graph()
            .map_err(|error| model_failure("parts_list", error))?;
        if let Some(id) = configured.active_configuration()
            && self
                .original
                .assembly
                .configurations
                .iter()
                .any(|configuration| configuration.id == id)
        {
            original
                .set_active_configuration(Some(id))
                .map_err(|error| model_failure("parts_list", error))?;
        }
        original
            .refresh_driven_patterns(session)
            .map_err(|error| model_failure("parts_list", error))?;
        let before = drawing
            .parts_list_items(&original)
            .map_err(|error| model_failure("parts_list", error))?;
        let rows = |parts: &[PartsListItem]| {
            parts
                .iter()
                .filter(|part| {
                    part.instances
                        .iter()
                        .any(|id| self.instances.contains(id.as_str()))
                })
                .map(|part| {
                    json!({"part":part.part, "family":part.family, "quantity":part.quantity,
                    "instances":part.instances, "material":part.material})
                })
                .collect::<Vec<_>>()
        };
        Ok(
            json!({"before": rows(&before), "after": rows(after), "before_configuration": original.active_configuration()}),
        )
    }
}
