use super::*;

impl<'a> Parser<'a> {
    pub(super) fn before_de(&mut self, minimum: u8) -> Result<Expr, Diagnostic> {
        let old = std::mem::replace(&mut self.attribute_de, false);
        let result = self.expression_level(minimum);
        self.attribute_de = old;
        result
    }

    pub(super) fn grouped_argument(&mut self) -> Result<Expr, Diagnostic> {
        let pos = self.token().position;
        let mut values = vec![self.before_de(3)?];
        while self.take("&") {
            values.push(self.before_de(3)?);
        }
        if values.len() == 1 {
            Ok(values.remove(0))
        } else {
            Ok(vec![Instruction::Alternatives(values, pos)])
        }
    }

    pub(super) fn expression(&mut self) -> Result<Expr, Diagnostic> {
        self.expression_level(0)
    }

    pub(super) fn expression_level(&mut self, minimum: u8) -> Result<Expr, Diagnostic> {
        let mut out = Vec::new();
        self.expression_into(minimum, 0, &mut out)?;
        Ok(out)
    }

    pub(super) fn arguments(
        &mut self,
        closing: &str,
        depth: usize,
    ) -> Result<Vec<Expr>, Diagnostic> {
        let mut args = Vec::new();
        if !self.take(closing) {
            loop {
                let mut arg = Vec::new();
                self.expression_into(0, depth + 1, &mut arg)?;
                args.push(arg);
                if !self.take(",") {
                    break;
                }
            }
            self.require(closing)?;
        }
        Ok(args)
    }

    pub(super) fn expression_into(
        &mut self,
        minimum: u8,
        depth: usize,
        out: &mut Expr,
    ) -> Result<(), Diagnostic> {
        let token = self.advance();
        token.position.check_depth(depth)?;
        let start = out.len();
        match token.kind {
            Kind::Symbol("(") => {
                self.expression_into(0, depth + 1, out)?;
                self.require(")")?;
            }
            Kind::Symbol("[") => {
                let name = self.name()?;
                self.require("]")?;
                out.push(Instruction::NameOf(name, token.position));
            }
            Kind::Symbol("<<") => {
                let mut inner = Vec::new();
                self.expression_into(4, depth + 1, &mut inner)?;
                self.require(">>")?;
                out.push(Instruction::Indirect(inner, token.position));
            }
            Kind::Symbol("#" | "µ") => {
                self.expression_into(8, depth + 1, out)?;
                out.push(Instruction::Unary(
                    if token.kind == Kind::Symbol("#") {
                        "clone"
                    } else {
                        "unicode"
                    }
                    .into(),
                    token.position,
                ));
            }
            Kind::Symbol("{") => out.push(Instruction::Casier(
                self.arguments("}", depth)?,
                token.position,
            )),
            Kind::Symbol("-" | "+") => {
                self.expression_into(8, depth + 1, out)?;
                let op = if token.kind == Kind::Symbol("-") {
                    "-"
                } else {
                    "+"
                };
                out.push(Instruction::Unary(op.to_owned(), token.position));
            }
            Kind::Symbol("|") => out.push(Instruction::Literal(Value::Text("\n".to_owned()))),
            Kind::Number(number) => out.push(Instruction::Literal(Value::Number(parse_number(
                number,
                token.position,
            )?))),
            Kind::Note(note) => out.push(Instruction::Actor(format!("'{note}'"), token.position)),
            Kind::Text(text) => out.push(Instruction::Interpolate(fragments(text))),
            Kind::Word(word) => {
                let lower = word.to_lowercase();
                if is_builtin(&lower) && !self.matches("(") {
                    self.expression_into(8, depth + 1, out)?;
                    out.push(Instruction::Unary(lower, token.position));
                } else {
                    self.current -= 1;
                    let name = self.name()?;
                    if self.take("(") {
                        out.push(Instruction::Call(
                            name,
                            self.arguments(")", depth)?,
                            token.position,
                        ));
                    } else {
                        out.push(Instruction::Actor(name, token.position));
                    }
                }
            }
            _ => return Err(token.position.error("expression attendue")),
        }
        loop {
            let token = self.token();
            if self.take("{") {
                let closing = if token.kind == Kind::Symbol("{") {
                    "}"
                } else {
                    "]"
                };
                let indices = self.arguments(closing, depth)?;
                if indices.is_empty() {
                    return Err(token.position.error("indice attendu"));
                }
                out.push(Instruction::Select(indices, token.position));
                continue;
            }
            if self.take(".") {
                let name = self.name()?;
                self.require("(")?;
                out.push(Instruction::Method(
                    name,
                    self.arguments(")", depth)?,
                    token.position,
                ));
                continue;
            }
            if self.take("@") || self.attribute_de && self.take("de") {
                let [Instruction::Actor(name, _)] = &out[start..] else {
                    return Err(token.position.error("attribut attendu"));
                };
                let name = name.clone();
                out.truncate(start);
                self.expression_into(8, depth + 1, out)?;
                out.push(Instruction::Attribute(name, token.position));
                continue;
            }
            let Some((op, precedence)) = binary(token) else {
                break;
            };
            if precedence < minimum {
                break;
            }
            self.advance();
            if self.matches("+") || self.matches("-") {
                return Err(self.token().position.error(
                    "parenthesize a signed operand after a binary operator, for example 3 + (-2)",
                ));
            }
            self.expression_into(precedence + 1, depth + 1, out)?;
            out.push(Instruction::Binary(op, token.position));
        }
        Ok(())
    }
}

fn binary(token: Token<'_>) -> Option<(Binary, u8)> {
    use Binary::*;
    let op = match token.kind {
        Kind::Word(word) => match word.to_lowercase().as_str() {
            "ou" => (Or, 1),
            "xou" => (Xor, 1),
            "et" => (And, 2),
            "sup" => (Compare(Comparison::Greater), 3),
            "inf" => (Compare(Comparison::Less), 3),
            "égal" | "égale" => (Compare(Comparison::Equal), 3),
            "diff" => (Compare(Comparison::Unequal), 3),
            "rg" => (LeftShift, 6),
            "rd" => (RightShift, 6),
            "mod" | "modulo" => (Modulo, 6),
            "puiss" | "puissance" => (Power, 7),
            _ => return None,
        },
        Kind::Symbol("&") => (Join, 0),
        Kind::Symbol("=" | "==") => (Compare(Comparison::Equal), 3),
        Kind::Symbol("!=") => (Compare(Comparison::Unequal), 3),
        Kind::Symbol("<") => (Compare(Comparison::Less), 3),
        Kind::Symbol("<=") => (Compare(Comparison::LessEqual), 3),
        Kind::Symbol(">") => (Compare(Comparison::Greater), 3),
        Kind::Symbol(">=") => (Compare(Comparison::GreaterEqual), 3),
        Kind::Symbol("+") => (Add, 4),
        Kind::Symbol("-") => (Subtract, 4),
        Kind::Symbol("*") => (Multiply, 5),
        Kind::Symbol("/") => (Divide, 5),
        _ => return None,
    };
    Some(op)
}

fn fragments(text: &str) -> Vec<Fragment> {
    let mut fragments = Vec::new();
    let mut rest = text;
    while let Some((prefix, expression)) = rest.split_once('{') {
        let Some((expression, tail)) = expression.split_once('}') else {
            break;
        };
        if expression.is_empty() {
            fragments.push(Fragment::Text(format!("{prefix}{{}}")));
        } else {
            let open = if let Some(prefix) = prefix.strip_suffix('$') {
                fragments.push(Fragment::Text(prefix.to_owned()));
                "$"
            } else {
                fragments.push(Fragment::Text(prefix.to_owned()));
                ""
            };
            fragments.push(Fragment::Expression(
                expression.to_owned(),
                format!("{open}{{{expression}}}"),
            ));
        }
        rest = tail;
    }
    fragments.push(Fragment::Text(rest.to_owned()));
    fragments
}
