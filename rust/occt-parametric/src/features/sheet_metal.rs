//! Sheet-metal parts and their flat patterns.

use super::*;

impl ExecuteOperation for SheetMetalOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let SheetMetalOperation { definition } = self;
        let Execution {
            session,
            parameters,
            ..
        } = *execution;
        definition.generate(session, parameters)
    }
}

impl ExecuteOperation for SheetMetalFlatOperation {
    fn execute<'session>(
        &self,
        execution: &Execution<'_, 'session>,
    ) -> Result<Shape<'session>, ModelError> {
        let SheetMetalFlatOperation {
            input,
            neutral_factor,
            bend_table,
        } = self;
        let Execution {
            session,
            definitions,
            parameters,
            ..
        } = *execution;
        let Some(FeatureDefinition {
            operation: FeatureOperation::SheetMetal(SheetMetalOperation { definition }),
            ..
        }) = definitions.by_id.get(input.as_str()).copied()
        else {
            return Err(ModelError::new(
                "flat pattern input must directly name a sheet-metal feature",
            ));
        };
        definition.generate_flat(
            session,
            parameters,
            scalar(neutral_factor, parameters, Dimension::Scalar)?,
            bend_table.as_deref(),
        )
    }
}
