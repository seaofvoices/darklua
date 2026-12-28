use crate::nodes::{Prefix, Token, Type, TypeParameter};

/// Contains token information for a type instantiation expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeInstantiationTokens {
    /// The first opening angle bracket token in the double `<<`.
    pub first_opening_list: Token,
    /// The second opening angle bracket token in the double `<<`.
    pub second_opening_list: Token,
    /// The first closing angle bracket token in the double `>>`.
    pub first_closing_list: Token,
    /// The second closing angle bracket token in the double `>>`.
    pub second_closing_list: Token,
    /// The comma tokens.
    pub commas: Vec<Token>,
}

impl TypeInstantiationTokens {
    super::impl_token_fns!(
        target = [first_opening_list, second_opening_list, first_closing_list, second_closing_list]
        iter = [commas]
    );
}

/// Represents a Luau type instantiation expression.
///
/// A type instantiation applies generic type arguments to a prefix using double
/// angle bracket notation, such as `Foo<<Bar, Baz>>`. It consists of a prefix
/// (the type or expression being instantiated) and a list of type arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeInstantiationExpression {
    prefix: Prefix,
    types: Vec<TypeParameter>,
    tokens: Option<TypeInstantiationTokens>,
}

impl TypeInstantiationExpression {
    /// Creates a new type instantiation expression with the given prefix and type arguments.
    pub fn new(prefix: impl Into<Prefix>, types: Vec<Type>) -> Self {
        Self::with_type_parameters(prefix, types.into_iter().map(TypeParameter::Type).collect())
    }

    /// Creates a type instantiation with type and type pack arguments.
    pub fn with_type_parameters(prefix: impl Into<Prefix>, types: Vec<TypeParameter>) -> Self {
        Self {
            prefix: prefix.into(),
            types,
            tokens: None,
        }
    }

    /// Attaches tokens to this type instantiation expression.
    pub fn with_tokens(mut self, tokens: TypeInstantiationTokens) -> Self {
        self.tokens = Some(tokens);
        self
    }

    /// Attaches tokens to this type instantiation expression.
    pub fn set_tokens(&mut self, tokens: TypeInstantiationTokens) {
        self.tokens = Some(tokens);
    }

    /// Returns a reference to the tokens attached to this type instantiation expression, if any.
    pub fn get_tokens(&self) -> Option<&TypeInstantiationTokens> {
        self.tokens.as_ref()
    }

    /// Returns a reference to the prefix of this type instantiation expression.
    pub fn get_prefix(&self) -> &Prefix {
        &self.prefix
    }

    /// Returns an iterator over the ordinary type arguments (excluding type packs).
    pub fn iter_types(&self) -> impl Iterator<Item = &Type> {
        self.types.iter().filter_map(|parameter| match parameter {
            TypeParameter::Type(r#type) => Some(r#type),
            _ => None,
        })
    }

    /// Returns the number of ordinary type arguments (excluding type packs).
    pub fn types_len(&self) -> usize {
        self.iter_types().count()
    }

    /// Returns all type arguments, including type packs, in source order.
    pub fn iter_type_parameters(&self) -> impl Iterator<Item = &TypeParameter> {
        self.types.iter()
    }

    /// Returns the total number of type arguments, including type packs.
    pub fn type_parameters_len(&self) -> usize {
        self.types.len()
    }

    /// Returns a mutable reference to the prefix of this type instantiation expression.
    pub fn mutate_prefix(&mut self) -> &mut Prefix {
        &mut self.prefix
    }

    /// Returns a mutable iterator over the ordinary type arguments (excluding type packs).
    pub fn iter_mut_types(&mut self) -> impl Iterator<Item = &mut Type> {
        self.types
            .iter_mut()
            .filter_map(|parameter| match parameter {
                TypeParameter::Type(r#type) => Some(r#type),
                _ => None,
            })
    }

    /// Returns a mutable iterator over all type arguments, including type packs.
    pub fn iter_mut_type_parameters(&mut self) -> impl Iterator<Item = &mut TypeParameter> {
        self.types.iter_mut()
    }

    /// Returns a mutable reference to the first token of this type instantiation expression,
    /// creating it if missing.
    pub fn mutate_first_token(&mut self) -> &mut crate::nodes::Token {
        self.prefix.mutate_first_token()
    }

    /// Returns a mutable reference to the last token of this type instantiation expression,
    /// creating it if missing.
    pub fn mutate_last_token(&mut self) -> &mut Token {
        if self.tokens.is_none() {
            self.tokens = Some(TypeInstantiationTokens {
                first_opening_list: Token::from_content("<"),
                second_opening_list: Token::from_content("<"),
                first_closing_list: Token::from_content(">"),
                second_closing_list: Token::from_content(">"),
                commas: (0..self.types.len().saturating_sub(1))
                    .map(|_| Token::from_content(","))
                    .collect(),
            });
        }
        &mut self.tokens.as_mut().unwrap().second_closing_list
    }

    super::impl_token_fns!(iter = [tokens]);
}
