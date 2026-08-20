/// Automatically implements [`nom::Parser`] for your token type.
///
/// ### Example
///
/// ```
/// #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
/// enum Token {
///     #[token("test")]
///     Test,
/// }
///
/// logos_nom_bridge::token_parser!(token: Token);
/// ```
///
/// You can use your own error type. Since `logos-nom-bridge` v0.2, `nom`'s [`nom::Parser`]
/// trait requires the error type to implement [`nom::error::ParseError`]:
///
/// ```
/// # #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
/// # enum Token {
/// #     #[token("test")]
/// #     Test,
/// # }
/// #
/// logos_nom_bridge::token_parser!(
///     token: Token,
///     error: MyError = MyError::WrongToken,
/// );
///
/// enum MyError {
///     WrongToken,
/// }
///
/// impl<I> nom::error::ParseError<I> for MyError {
///     fn from_error_kind(_input: I, _kind: nom::error::ErrorKind) -> Self {
///         MyError::WrongToken
///     }
///
///     fn append(_input: I, _kind: nom::error::ErrorKind, other: Self) -> Self {
///         other
///     }
/// }
/// ```
///
/// It's possible to store the input and/or the expected token in the error:
///
/// ```
/// # #[derive(Clone, Copy, Debug, PartialEq, Eq, logos::Logos)]
/// # enum Token {
/// #     #[token("test")]
/// #     Test,
/// # }
/// #
/// logos_nom_bridge::token_parser!(
///     token: Token,
///     error<'src>(input, token): MyError<'src> = MyError::WrongToken {
///         input,
///         expected: *token,
///     }
/// );
///
/// enum MyError<'src> {
///     WrongToken {
///         input: logos_nom_bridge::Tokens<'src, Token>,
///         expected: Token,
///     },
/// }
///
/// impl<'src> nom::error::ParseError<logos_nom_bridge::Tokens<'src, Token>> for MyError<'src> {
///     fn from_error_kind(
///         input: logos_nom_bridge::Tokens<'src, Token>,
///         _kind: nom::error::ErrorKind,
///     ) -> Self {
///         MyError::WrongToken { input, expected: Token::Test }
///     }
///
///     fn append(
///         _input: logos_nom_bridge::Tokens<'src, Token>,
///         _kind: nom::error::ErrorKind,
///         other: Self,
///     ) -> Self {
///         other
///     }
/// }
/// ```
///
/// ### Note on invalid tokens
///
/// A lexing failure at the current position (i.e. input that doesn't match any token
/// definition) is treated the same as any other token that isn't the one that's being
/// matched: it results in a parse error, using the same `error` expression as a mismatch.
#[macro_export]
macro_rules! token_parser {
    (
        token: $token_ty:ty $(,)?
    ) => {
        $crate::token_parser!(
            token: $token_ty,
            error<'source>(input, token): ::nom::error::Error<$crate::Tokens<'source, $token_ty>> =
                ::nom::error::Error::new(input, ::nom::error::ErrorKind::IsA),
        );
    };

    (
        token: $token_ty:ty,
        error: $error_ty:ty = $error:expr $(,)?
    ) => {
        $crate::token_parser!(
            token: $token_ty,
            error<'source>(input, token): $error_ty = $error,
        );
    };

    (
        token: $token_ty:ty,
        error<$lt:lifetime>($input:ident, $token:ident): $error_ty:ty = $error:expr $(,)?
    ) => {
        impl<$lt> ::nom::Parser<$crate::Tokens<$lt, $token_ty>> for $token_ty {
            type Output = &$lt str;
            type Error = $error_ty;

            fn process<OM: ::nom::OutputMode>(
                &mut self,
                $input: $crate::Tokens<$lt, $token_ty>,
            ) -> ::nom::PResult<OM, $crate::Tokens<$lt, $token_ty>, Self::Output, Self::Error>
            {
                match $input.peek() {
                    ::core::option::Option::Some((::core::result::Result::Ok(__token), __s))
                        if __token == *self =>
                    {
                        ::core::result::Result::Ok((
                            $input.advance(),
                            <OM::Output as ::nom::Mode>::bind(|| __s),
                        ))
                    }
                    _ => {
                        let $token = self;
                        ::core::result::Result::Err(::nom::Err::Error(
                            <OM::Error as ::nom::Mode>::bind(|| $error),
                        ))
                    }
                }
            }
        }
    };
}

/// Generates a nom parser function to parse an enum variant that contains data.
///
/// ### Example
///
/// ```
/// #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
/// enum Token {
///     #[regex(r"-?[0-9]+", |lex| lex.slice().parse().ok())]
///     Number(i64),
///
///     // etc.
/// }
///
/// enum Op {
///     Number(i64),
///     // etc.
/// }
///
/// // Parse a `Token::Number` and return it as an `Op::Number`
/// logos_nom_bridge::data_variant_parser! {
///     fn parse_number(input) -> Result<Op>;
///     pattern = Token::Number(n) => Op::Number(n);
/// }
/// ```
///
/// And with a custom error:
///
/// ```
/// # #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
/// # enum Token {
/// #     #[regex(r"-?[0-9]+", |lex| lex.slice().parse().ok())]
/// #     Number(i64),
/// # }
/// #
/// # enum Op {
/// #     Number(i64),
/// # }
/// #
/// enum MyError {
///     WrongToken,
///     // etc.
/// }
///
/// logos_nom_bridge::data_variant_parser! {
///     fn parse_number(input) -> Result<Op, MyError>;
///
///     pattern = Token::Number(n) => Op::Number(n);
///     error = MyError::WrongToken;
/// }
/// ```
///
/// It's possible to store the input in the error:
///
/// ```
/// # #[derive(Clone, Debug, PartialEq, Eq, logos::Logos)]
/// # enum Token {
/// #     #[regex(r"-?[0-9]+", |lex| lex.slice().parse().ok())]
/// #     Number(i64),
/// # }
/// #
/// # enum Op {
/// #     Number(i64),
/// # }
/// #
/// use logos_nom_bridge::Tokens;
///
/// enum MyError<'src> {
///     WrongToken {
///         input: Tokens<'src, Token>,
///     },
///     // etc.
/// }
///
/// logos_nom_bridge::data_variant_parser! {
///     fn parse_number<'src>(input) -> Result<Op, MyError<'src>>;
///
///     pattern = Token::Number(n) => Op::Number(n);
///     error = MyError::WrongToken { input };
/// }
/// ```
#[macro_export]
macro_rules! data_variant_parser {
    (
        fn $fn_name:ident($input:ident) -> Result<$ok_ty:ty>;

        pattern = $type:ident :: $variant:ident $data:tt => $res:expr;
    ) => {
        $crate::data_variant_parser! {
            fn $fn_name<'src>($input) -> Result<
                $ok_ty,
                ::nom::error::Error<$crate::Tokens<'src, $type>>,
            >;

            pattern = $type :: $variant $data => $res;
            error = ::nom::error::Error::new($input, ::nom::error::ErrorKind::IsA);
        }
    };

    (
        fn $fn_name:ident($input:ident) -> Result<$ok_ty:ty, $error_ty:ty $(,)?>;

        pattern = $type:ident :: $variant:ident $data:tt => $res:expr;
        error = $error:expr;
    ) => {
        $crate::data_variant_parser! {
            fn $fn_name<'src>($input) -> Result<$ok_ty, $error_ty>;

            pattern = $type :: $variant $data => $res;
            error = $error;
        }
    };

    (
        fn $fn_name:ident<$lt:lifetime>($input:ident) -> Result<$ok_ty:ty, $error_ty:ty $(,)?>;

        pattern = $type:ident :: $variant:ident $data:tt => $res:expr;
        error = $error:expr;
    ) => {
        fn $fn_name<$lt>(
            $input: $crate::Tokens<$lt, $type>,
        ) -> ::nom::IResult<$crate::Tokens<$lt, $type>, $ok_ty, $error_ty> {
            match $input.peek() {
                ::core::option::Option::Some((
                    ::core::result::Result::Ok($type::$variant $data),
                    _,
                )) => ::core::result::Result::Ok(($input.advance(), $res)),
                _ => ::core::result::Result::Err(::nom::Err::Error($error)),
            }
        }
    };
}
