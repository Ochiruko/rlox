# Suggested Structure

This is really, really important: Rust allows cyclic dependencies in its module system.

```json
{
    "PROJECT" : {
        "MODULE" : {
            "NAME" : "main",
            "DEPENDENCIES" : [
                "scanner",
                "tokens",
                "ast::lit",
                "parser",
                "ast::expr",
                "ast::stmt",
                "interpreter",
                "environment"
            ],
            "FUNCTIONS" : [
                "fn main() -> Option<()>"
            ]
        },

        "MODULE": {
            "NAME" : "token",
            "DEPENDENCIES" : [
                "ast::lit"
            ],
            "TYPES" : [
                "Token"
            ]
        }

        "MODULE" : {
            "NAME": "scanner",
            "DEPENDENCIES" : [
                "main",
                "token"
            ],
            "FUNCTIONS" : [
                "fn scan(&str) -> Vec<Token>"
            ]
        },

        "MODULE": {
            "NAME": "parser",
            "DEPENDENCIES": [
                "token",
                "ast::expr",
                "ast::stmt"
            ],
            "FUNCTIONS" : {
                "fn parse_*(&Vec<Token>) -> *"
            }
        },
        "MODULE" : {
            "NAME": "interpreter",
            "DEPENDENCIES" : [
                "ast::expr",
                "ast::stmt"
            ],
            "FUNCTIONS" : "todo"
        },
        "MODULE" : {
            "NAME" : "ast::expr",
            "DEPENDENCIES" : [
                "token"
                "ast::lit",
                "interpreter"
            ]
            "FUNCTIONS" : [
                "fn evaluate(&Expr, &mut Interpreter) -> Result<Lit, String>"
            ],
            "RE-EXPORTS" : [
                "ast::lit::Lit"
            ]
            "TYPES" : [
                "Expr"
            ]
        },
        "MODULE" : {
            "NAME" : "ast::stmt",
            "DEPENDENCIES" : [
                "ast::expr",
                "interpreter"
            ],
            "FUNCTIONS" : [
                "fn execute(&Stmt, &mut Interpreter) -> Result<(), String>"
            ],
            "TYPES" : [
                "Stmt"
            ]
        },
        "MODULE" : "ast::lit",
            "DEPENDENCIES" : []
            "FUNCTIONS" : [
                "fn pretty_print(&Lit) -> String"
            ],
            "TYPES" : [
                "Lit"
            ]
    }
}
```
