//! # logos-nom-bridge
//!
//! A [`logos::Lexer`] wrapper than can be used as an input for
//! [nom](https://docs.rs/nom/8.0.0/nom/index.html).
//!
//! ### Simple example
//!
//! ```
//! // First, create a `logos` lexer:
//!
//! #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
//! #[logos(skip r"[ \t\n\f]+")]
//! enum Token {
//!     #[token("+")]
//!     Plus,
//!
//!     #[token("-")]
//!     Minus,
//!
//!     #[regex(r"-?[0-9]+", |lex| lex.slice().parse().ok())]
//!     Number(i64),
//! }
//!
//! // Then, write a nom parser that accepts a `Tokens<'_, Token>` as input:
//!
//! use logos_nom_bridge::Tokens;
//!
//! type Input<'source> = Tokens<'source, Token>;
//!
//! #[derive(Debug, PartialEq, Eq)]
//! enum Op {
//!     Number(i64),
//!     Addition(Box<(Op, Op)>),
//!     Subtraction(Box<(Op, Op)>),
//! }
//!
//! fn parse_expression(input: Input<'_>) -> nom::IResult<Input<'_>, Op> {
//! #   use nom::{branch::alt, combinator::map, Parser};
//! #
//! #   fn parse_number(input: Input<'_>) -> nom::IResult<Input<'_>, Op> {
//! #       match input.peek() {
//! #           Some((Ok(Token::Number(n)), _)) => Ok((input.advance(), Op::Number(n))),
//! #           _ => Err(nom::Err::Error(nom::error::Error::new(
//! #               input,
//! #               nom::error::ErrorKind::IsA,
//! #           ))),
//! #       }
//! #   }
//! #   logos_nom_bridge::token_parser!(token: Token);
//! #
//! #   alt((
//! #       map(
//! #           (parse_number, alt((Token::Plus, Token::Minus)), parse_expression),
//! #           |(a, op, b)| {
//! #               if op == "+" {
//! #                   Op::Addition(Box::new((a, b)))
//! #               } else {
//! #                   Op::Subtraction(Box::new((a, b)))
//! #               }
//! #           },
//! #       ),
//! #       parse_number,
//! #   ))
//! #   .parse(input)
//!     // zip
//! }
//!
//! // Finally, you can use it to parse a string:
//!
//! let input = "10 + 3 - 4";
//! let tokens = Tokens::new(input);
//!
//! let (rest, parsed) = parse_expression(tokens).unwrap();
//!
//! assert!(rest.is_empty());
//! assert_eq!(
//!     parsed,
//!     Op::Addition(Box::new((
//!         Op::Number(10),
//!         Op::Subtraction(Box::new((
//!             Op::Number(3),
//!             Op::Number(4),
//!         ))),
//!     ))),
//! )
//! ```
//!
//! ## Handling of invalid tokens
//!
//! Since `logos` 0.13, a [`Lexer`] no longer yields tokens directly: it yields
//! `Result<Token, Token::Error>`, so that lexing failures (characters that don't match any
//! token definition) are reported instead of silently swallowed into a catch-all variant. This
//! crate follows suit: [`Tokens::peek`] returns `Option<(Result<T, T::Error>, &str)>`, and the
//! [`token_parser`] / [`data_variant_parser`] macros treat a lexing failure the same as any
//! other non-matching token, i.e. as a normal parse error.
//!
//! ## `no_std` support
//!
//! This crate is `no_std` by default; enable the `std` feature (on by default at the
//! `logos-nom-bridge` level, but see the note on your `Cargo.toml` below) to pull in
//! `std`-based trait impls from `nom` and `logos`. There's also an `alloc` feature for
//! environments that have a global allocator but not the rest of `std`.
//!
//! ## Macros
//!
//! You can implement [`nom::Parser`] for your token type with the [`token_parser`] macro:
//!
//! ```
//! # #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
//! # enum Token {
//! #     #[token("test")]
//! #     Test,
//! # }
//! #
//! logos_nom_bridge::token_parser!(token: Token);
//! ```
//!
//! If some enum variants of your token type contain data, you can implement a [`nom::Parser`]
//! for them using the [`data_variant_parser`] macro:
//!
//! ```
//! # enum Op { Number(i64) }
//! #
//! #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
//! enum Token {
//!     #[regex(r"-?[0-9]+", |lex| lex.slice().parse().ok())]
//!     Number(i64),
//!
//!     // etc.
//! }
//!
//! logos_nom_bridge::data_variant_parser! {
//!     fn parse_number(input) -> Result<Op>;
//!     pattern = Token::Number(n) => Op::Number(n);
//! }
//! ```

#![cfg_attr(not(feature = "std"), no_std)]

mod macros;

use core::fmt;

use logos::{Lexer, Logos, Span, SpannedIter};
use nom::{Input, Needed};

/// A [`logos::Lexer`] wrapper than can be used as an input for
/// [nom](https://docs.rs/nom/8.0.0/nom/index.html).
///
/// You can find an example in the [module-level docs](..).
pub struct Tokens<'i, T>
where
    T: Logos<'i>,
{
    lexer: Lexer<'i, T>,
}

impl<'i, T> Clone for Tokens<'i, T>
where
    T: Logos<'i> + Clone,
    T::Extras: Clone,
{
    fn clone(&self) -> Self {
        Self {
            lexer: self.lexer.clone(),
        }
    }
}

impl<'i, T> Tokens<'i, T>
where
    T: Logos<'i, Source = str> + Clone,
    T::Extras: Default + Clone,
{
    /// Creates a new [`Tokens`] value, wrapping a [`logos::Lexer`] over the given input.
    pub fn new(input: &'i str) -> Self {
        Tokens {
            lexer: Lexer::new(input),
        }
    }

    /// The number of bytes that haven't been tokenized yet.
    pub fn len(&self) -> usize {
        self.lexer.source().len() - self.lexer.span().end
    }

    /// Returns `true` if there's no more input left to tokenize.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The part of the source that hasn't been tokenized yet.
    pub fn remainder(&self) -> &'i str {
        self.lexer.remainder()
    }

    /// Lexes and returns the next token (and its underlying source slice) without consuming
    /// it. Returns `None` when there's no input left. The token is wrapped in a `Result`,
    /// since the next slice of input might not match any token definition.
    pub fn peek(&self) -> Option<(Result<T, T::Error>, &'i str)> {
        let mut iter = self.lexer.clone().spanned();
        iter.next().map(|(t, span)| (t, &self.lexer.source()[span]))
    }

    /// Consumes and discards the next token, returning the advanced [`Tokens`].
    pub fn advance(mut self) -> Self {
        self.lexer.next();
        self
    }
}

impl<'i, T> PartialEq for Tokens<'i, T>
where
    T: PartialEq + Logos<'i> + Clone,
    T::Extras: Clone,
{
    fn eq(&self, other: &Self) -> bool {
        Iterator::eq(self.lexer.clone(), other.lexer.clone())
    }
}

impl<'i, T> Eq for Tokens<'i, T>
where
    T: Eq + Logos<'i> + Clone,
    T::Extras: Clone,
{
}

impl<'i, T> fmt::Debug for Tokens<'i, T>
where
    T: fmt::Debug + Logos<'i, Source = str>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let source = self.lexer.source();
        let start = self.lexer.span().end;
        f.debug_tuple("Tokens").field(&&source[start..]).finish()
    }
}

impl<'i, T> Default for Tokens<'i, T>
where
    T: Logos<'i, Source = str>,
    T::Extras: Default,
{
    fn default() -> Self {
        Tokens {
            lexer: Lexer::new(""),
        }
    }
}

/// An iterator, that (similarly to [`core::iter::Enumerate`]) produces byte offsets of the
/// tokens.
pub struct IndexIterator<'i, T>
where
    T: Logos<'i>,
{
    logos: Lexer<'i, T>,
}

impl<'i, T> Iterator for IndexIterator<'i, T>
where
    T: Logos<'i>,
{
    type Item = (usize, (Result<T, T::Error>, Span));

    fn next(&mut self) -> Option<Self::Item> {
        self.logos.next().map(|t| {
            let span = self.logos.span();
            (span.start, (t, span))
        })
    }
}

impl<'i, T> Input for Tokens<'i, T>
where
    T: Logos<'i, Source = str> + Clone,
    T::Extras: Default + Clone,
{
    type Item = (Result<T, T::Error>, Span);

    type Iter = SpannedIter<'i, T>;

    type IterIndices = IndexIterator<'i, T>;

    fn input_len(&self) -> usize {
        self.len()
    }

    fn take(&self, index: usize) -> Self {
        Tokens {
            lexer: Lexer::new(&self.remainder()[..index]),
        }
    }

    fn take_from(&self, index: usize) -> Self {
        Tokens {
            lexer: Lexer::new(&self.remainder()[index..]),
        }
    }

    fn take_split(&self, index: usize) -> (Self, Self) {
        let (prefix, suffix) = self.remainder().split_at(index);
        (
            Tokens {
                lexer: Lexer::new(suffix),
            },
            Tokens {
                lexer: Lexer::new(prefix),
            },
        )
    }

    fn position<P>(&self, predicate: P) -> Option<usize>
    where
        P: Fn(Self::Item) -> bool,
    {
        let mut iter = self.lexer.clone().spanned();
        iter.find(|t| predicate(t.clone()))
            .map(|(_, span)| span.start)
    }

    fn iter_elements(&self) -> Self::Iter {
        self.lexer.clone().spanned()
    }

    fn iter_indices(&self) -> Self::IterIndices {
        IndexIterator {
            logos: self.lexer.clone(),
        }
    }

    fn slice_index(&self, count: usize) -> Result<usize, Needed> {
        let mut cnt = 0;
        for (_, span) in self.lexer.clone().spanned() {
            if cnt == count {
                return Ok(span.start);
            }
            cnt += 1;
        }
        if cnt == count {
            return Ok(self.len());
        }
        Err(Needed::Unknown)
    }
}
