use crate::{custom_macros::boxed, fml_vec};
use std::{collections::BTreeSet, fmt::Display};

#[derive(Debug, Hash, Clone, PartialOrd, Ord)]
pub enum Formula {
    True,
    False,
    Atom(usize),
    Not(Box<Formula>),
    Knowledge(usize, Box<Formula>),
    DistributedKnowledge(Box<Formula>),
    CommonKnowledge(Box<Formula>),
    And(Vec<Box<Formula>>),
    Or(Vec<Box<Formula>>),
}

impl Formula {
    pub fn flatten(&self) -> Formula {
        match self {
            Formula::True => Formula::True,
            Formula::False => Formula::False,
            Formula::Atom(id) => Formula::Atom(*id),
            Formula::Not(subformula) => Formula::Not(boxed!(subformula.flatten())),
            Formula::Knowledge(id, subformula) => {
                Formula::Knowledge(*id, boxed!(subformula.flatten()))
            }
            Formula::DistributedKnowledge(subformula) => {
                Formula::DistributedKnowledge(boxed!(subformula.flatten()))
            }
            Formula::CommonKnowledge(subformula) => {
                Formula::CommonKnowledge(boxed!(subformula.flatten()))
            }
            Formula::And(subformulas) => {
                let flattened_subformulas = subformulas
                    .iter()
                    .flat_map(|formula| match formula.flatten() {
                        Formula::And(subformulas) => {
                            subformulas.iter().map(|f| boxed!(f.flatten())).collect()
                        }
                        _ => fml_vec!(formula.flatten()),
                    })
                    .collect();

                Formula::And(flattened_subformulas)
            }
            Formula::Or(subformulas) => {
                let flattened_subformulas = subformulas
                    .iter()
                    .flat_map(|formula| match formula.flatten() {
                        Formula::Or(subformulas) => {
                            subformulas.iter().map(|f| boxed!(f.flatten())).collect()
                        }
                        _ => fml_vec!(formula.flatten()),
                    })
                    .collect();

                Formula::Or(flattened_subformulas)
            }
        }
    }
}

impl PartialEq for Formula {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Formula::True, Formula::True) | (Formula::False, Formula::False) => true,
            (Formula::Atom(id), Formula::Atom(o_id)) => id == o_id,
            (Formula::Not(subformula), Formula::Not(o_subformula))
            | (
                Formula::DistributedKnowledge(subformula),
                Formula::DistributedKnowledge(o_subformula),
            )
            | (Formula::CommonKnowledge(subformula), Formula::CommonKnowledge(o_subformula)) => {
                subformula == o_subformula
            }
            (Formula::Knowledge(id, subformula), Formula::Knowledge(o_id, o_subformula)) => {
                id == o_id && subformula == o_subformula
            }
            (Formula::And(subformulas), Formula::And(o_subformulas))
            | (Formula::Or(subformulas), Formula::Or(o_subformulas)) => {
                if subformulas.len() != o_subformulas.len() {
                    return false;
                }

                let mut matched = vec![false; subformulas.len()];

                subformulas.iter().all(|f| {
                    if let Some(pos) = o_subformulas
                        .iter()
                        .enumerate()
                        .position(|(i, o_f)| !matched[i] && f == o_f)
                    {
                        matched[pos] = true;
                        true
                    } else {
                        false
                    }
                })
            }
            _ => false,
        }
    }
}

impl Eq for Formula {}

impl Display for Formula {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Formula::True => write!(f, "true"),
            Formula::False => write!(f, "false"),
            Formula::Atom(id) => write!(f, "p{}", id),
            Formula::Not(subformula) => match subformula.as_ref() {
                Formula::And(_) | Formula::Or(_) => write!(f, "~({})", subformula),
                _ => write!(f, "~{}", subformula),
            },
            Formula::Knowledge(id, subformula) => match subformula.as_ref() {
                Formula::And(_) | Formula::Or(_) => write!(f, "[r{}]({})", id, subformula),
                _ => write!(f, "[r{}]{}", id, subformula),
            },
            Formula::DistributedKnowledge(subformula) => match subformula.as_ref() {
                Formula::And(_) | Formula::Or(_) => write!(f, "D({})", subformula),
                _ => write!(f, "D{}", subformula),
            },
            Formula::CommonKnowledge(subformula) => match subformula.as_ref() {
                Formula::And(_) | Formula::Or(_) => write!(f, "C({})", subformula),
                _ => write!(f, "C{}", subformula),
            },
            Formula::And(subformulas) => {
                let result = subformulas
                    .iter()
                    .map(|formula| match formula.as_ref() {
                        Formula::And(_) | Formula::Or(_) => format!("({})", formula),
                        _ => format!("{}", formula),
                    })
                    .collect::<Vec<String>>()
                    .join(" & ");

                write!(f, "{}", result)
            }
            Formula::Or(subformulas) => {
                let result = subformulas
                    .iter()
                    .map(|formula| match formula.as_ref() {
                        Formula::And(_) | Formula::Or(_) => format!("({})", formula),
                        _ => format!("{}", formula),
                    })
                    .collect::<Vec<String>>()
                    .join(" | ");

                write!(f, "{}", result)
            }
        }
    }
}

pub type FormulaSet = BTreeSet<Formula>;

#[cfg(test)]
mod test {
    use anyhow::Result;

    use super::*;
    use crate::{boxed, fml_vec, lexer, parser};

    fn tokenize(fml_str: &str) -> Result<Vec<lexer::lexer_tokens::LexerToken>> {
        let mut lexer = lexer::Lexer::new();
        lexer.tokenize(fml_str)
    }

    fn parse_formula(fml_str: &str) -> Result<Box<Formula>> {
        let tokens = tokenize(fml_str)?;
        let mut parser = parser::Parser::new(&tokens);
        parser.parse()
    }

    #[test]
    fn constants_equality() {
        // True is equal
        assert_eq!(Formula::True, Formula::True);

        // False is equal
        assert_eq!(Formula::True, Formula::True);
    }

    #[test]
    fn atom_equality() {
        assert_eq!(Formula::Atom(1), Formula::Atom(1));

        assert_ne!(Formula::Atom(1), Formula::Atom(2));
    }

    #[test]
    fn knowledge_equality() {
        let f1 = boxed!(Formula::Atom(1));
        let f2 = boxed!(Formula::Atom(2));

        assert_eq!(
            Formula::Knowledge(1, f1.clone()),
            Formula::Knowledge(1, f1.clone())
        );

        assert_ne!(
            Formula::Knowledge(1, f1.clone()),
            Formula::Knowledge(2, f1.clone())
        );

        assert_ne!(
            Formula::Knowledge(1, f1.clone()),
            Formula::Knowledge(1, f2.clone())
        );
    }

    #[test]
    fn distributed_knowledge_equality() {
        let f1 = boxed!(Formula::Atom(1));
        let f2 = boxed!(Formula::Atom(2));

        assert_eq!(
            Formula::DistributedKnowledge(f1.clone()),
            Formula::DistributedKnowledge(f1.clone())
        );

        assert_ne!(
            Formula::DistributedKnowledge(f1.clone()),
            Formula::DistributedKnowledge(f2.clone())
        );
    }

    #[test]
    fn common_knowledge_equality() {
        let f1 = boxed!(Formula::Atom(1));
        let f2 = boxed!(Formula::Atom(2));

        assert_eq!(
            Formula::CommonKnowledge(f1.clone()),
            Formula::CommonKnowledge(f1.clone())
        );

        assert_ne!(
            Formula::CommonKnowledge(f1.clone()),
            Formula::CommonKnowledge(f2.clone())
        );
    }

    #[test]
    fn and_equality() {
        let fs1 = fml_vec!(Formula::Atom(1), Formula::Atom(2));
        let fs2 = fml_vec!(Formula::Atom(2), Formula::Atom(1));
        let fs3 = fml_vec!(Formula::Atom(3), Formula::Atom(2));

        assert_eq!(Formula::And(fs1.clone()), Formula::And(fs1.clone()));

        assert_eq!(Formula::And(fs1.clone()), Formula::And(fs2.clone()));

        assert_ne!(Formula::And(fs1.clone()), Formula::And(fs3.clone()));
    }

    #[test]
    fn or_equality() {
        let fs1 = fml_vec!(Formula::Atom(1), Formula::Atom(2));
        let fs2 = fml_vec!(Formula::Atom(2), Formula::Atom(1));
        let fs3 = fml_vec!(Formula::Atom(3), Formula::Atom(2));

        assert_eq!(Formula::Or(fs1.clone()), Formula::Or(fs1.clone()));

        assert_eq!(Formula::Or(fs1.clone()), Formula::Or(fs2.clone()));

        assert_ne!(Formula::Or(fs1.clone()), Formula::Or(fs3.clone()));
    }

    #[test]
    fn simple_formula_inequality() -> Result<()> {
        let f1 = parse_formula("begin [r1]p1 & [r2]p1 & ~DCp1 end")?;
        let f2 = parse_formula("begin [r1]p1 & [r2]p2 | ~DCp2 end")?;

        assert_ne!(f1, f2);
        Ok(())
    }
}
