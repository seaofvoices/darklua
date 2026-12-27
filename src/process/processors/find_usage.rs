use std::{ops, ptr};

use crate::{
    nodes::{Block, Expression, FunctionStatement, Identifier, TypeField, TypeFunctionStatement},
    process::{
        IdentifierTracker, NodePostProcessor, NodePostVisitor, NodeProcessor, ScopePostVisitor,
    },
};

/// A processor to find usage of a given variable.
pub(crate) struct FindUsage<'a> {
    variable: &'a str,
    usage_found: bool,
    function_writes: Vec<*const FunctionStatement>,
    ignored_function: Option<*const FunctionStatement>,
    type_function_depth: usize,
    identifier_tracker: IdentifierTracker,
}

impl ops::Deref for FindUsage<'_> {
    type Target = IdentifierTracker;

    fn deref(&self) -> &Self::Target {
        &self.identifier_tracker
    }
}

impl ops::DerefMut for FindUsage<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.identifier_tracker
    }
}

impl<'a> FindUsage<'a> {
    pub fn new(variable: &'a str) -> Self {
        Self {
            variable,
            usage_found: false,
            function_writes: Vec::new(),
            ignored_function: None,
            type_function_depth: 0,
            identifier_tracker: Default::default(),
        }
    }

    pub fn find_after(
        &mut self,
        block: &mut Block,
        index: usize,
        extra: Option<&mut Expression>,
    ) -> bool {
        for statement in block.iter_mut_statements().skip(index + 1) {
            ScopePostVisitor::visit_statement(statement, self);
            if self.usage_found {
                return true;
            }
        }
        if let Some(statement) = block.mutate_last_statement() {
            ScopePostVisitor::visit_last_statement(statement, self);
        }
        if !self.usage_found {
            if let Some(expression) = extra {
                ScopePostVisitor::visit_expression(expression, self);
            }
        }
        self.usage_found
    }

    pub fn into_function_writes(self) -> Vec<*const FunctionStatement> {
        self.function_writes
    }

    fn verify_identifier(&mut self, variable: &Identifier) {
        if !self.usage_found
            && self.ignored_function.is_none()
            && variable.get_name() == self.variable
        {
            self.usage_found = !self.is_identifier_used(self.variable);
        }
    }
}

impl NodeProcessor for FindUsage<'_> {
    fn process_function_statement(&mut self, function: &mut FunctionStatement) {
        let name = function.get_name();
        if self.type_function_depth == 0
            && self.ignored_function.is_none()
            && name.get_name().get_name() == self.variable
            && name.get_field_names().is_empty()
            && !name.has_method()
            && !self.is_identifier_used(self.variable)
        {
            // Assigning a closure to this local doesn't read it, even if the closure
            // calls itself. A field or method declaration does read its receiver.
            let id = ptr::from_ref(&*function);
            self.function_writes.push(id);
            self.ignored_function = Some(id);
        }
    }

    fn process_type_function(&mut self, _: &mut TypeFunctionStatement) {
        // A type function runs in a separate environment from the surrounding locals.
        self.type_function_depth += 1;
    }

    fn process_variable_expression(&mut self, variable: &mut Identifier) {
        self.verify_identifier(variable);
    }

    fn process_type_field(&mut self, type_field: &mut TypeField) {
        self.verify_identifier(type_field.get_namespace());
    }
}

impl NodePostProcessor for FindUsage<'_> {
    fn process_after_type_function(&mut self, _: &mut TypeFunctionStatement) {
        self.type_function_depth -= 1;
    }

    fn process_after_function_statement(&mut self, function: &mut FunctionStatement) {
        if self.ignored_function == Some(ptr::from_ref(&*function)) {
            self.ignored_function = None;
        }
    }
}
