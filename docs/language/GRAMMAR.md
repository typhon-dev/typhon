# Typhon Language Grammar Specification (EBNF)

This document defines the formal grammar of the Typhon programming language using Extended
Backus-Naur Form (EBNF). Typhon is a statically typed language whose surface syntax is derived from
Python 3 and constrained by compile-time type requirements.

## EBNF Notation Used in This Document

- `::=` defines a production rule (non-terminal symbol)
- `|` indicates alternatives (choice)
- `[]` indicates optional elements (0 or 1 occurrence)
- `{}` indicates repetition (0 or more occurrences)
- `()` is used for grouping
- Terminal symbols are enclosed in single quotes: `'+'`
- Non-terminal symbols are in lowercase with underscores: `expression_list`
- UPPERCASE symbols represent lexical tokens: `NEWLINE`, `INDENT`, `DEDENT`

## 1. Module Structure and Top-Level Elements

```ebnf
# A module consists of zero or more statements
module ::= {statement}

# A statement can be a simple statement, compound statement, or declaration
statement ::= simple_statement | compound_statement | declaration

# A simple statement is a single statement terminated by a newline or semicolon
simple_statement ::= (
    expression_statement |
    assignment_statement |
    annotated_assignment_statement |
    augmented_assignment_statement |
    import_statement |
    from_import_statement |
    assert_statement |
    pass_statement |
    del_statement |
    global_statement |
    nonlocal_statement |
    return_statement |
    break_statement |
    continue_statement |
    raise_statement |
    yield_statement
) (NEWLINE | ';')

# A compound statement has a header and a suite
compound_statement ::= (
    if_statement |
    while_statement |
    for_statement |
    try_statement |
    with_statement |
    match_statement |
    async_for_statement |
    async_with_statement
)

# A declaration defines a new name
declaration ::= (
    function_declaration |
    class_declaration |
    type_declaration
)

# A block of indented statements
suite ::= NEWLINE INDENT {statement} DEDENT
```

## 2. Import Statements

```ebnf
# Simple import statement
import_statement ::= 'import' dotted_as_names

# Import with 'from' prefix
from_import_statement ::= 'from' (dotted_name | relative_module) 'import' import_selection
relative_module ::= '.' {'.'} [dotted_name]
import_selection ::= '*' | '(' import_as_names [','] ')' | import_as_names

# One or more dotted names with optional aliases
dotted_as_names ::= dotted_as_name {',' dotted_as_name}

# A dotted name with an optional alias
dotted_as_name ::= dotted_name ['as' identifier]

# One or more import names with optional aliases
import_as_names ::= import_as_name {',' import_as_name}

# An import name with an optional alias
import_as_name ::= identifier ['as' identifier]

# A name with dots (e.g., module.submodule)
dotted_name ::= identifier {'.' identifier}
```

A wildcard stands alone: `from pkg import *` is valid, but `from pkg import (*)` is not. Only a
parenthesized list of names may end in a comma, as in `from pkg import (x as y, z,)`. The parser
currently requires a module name after relative dots and does not yet handle `...` as three relative
levels.

## 3. Declarations

```ebnf
# Function declaration
function_declaration ::= ['async'] 'def' identifier parameters '->' type_annotation ':' suite

# Parameters for functions
parameters ::= '(' [parameter_list [',']] ')'

# Parameter list
parameter_list ::= positional_parameters [',' keyword_boundary] [',' kwargs] |
                   keyword_boundary [',' kwargs] |
                   kwargs

# A slash marks all preceding parameters as positional-only
positional_parameters ::= named_parameters [',' '/' [',' named_parameters]]
named_parameters ::= defparameter {',' defparameter}

# Keyword-only boundary
keyword_boundary ::= varargs [',' keyword_only_parameters] |
                     '*' ',' keyword_only_parameters

# Keyword-only parameters
keyword_only_parameters ::= named_parameters

# Default parameter
defparameter ::= identifier ':' type_annotation ['=' expression]

# Variable arguments parameter
varargs ::= '*' identifier ':' type_annotation

# Keyword arguments parameter
kwargs ::= '**' identifier ':' type_annotation

# Class declaration
class_declaration ::= 'class' identifier ['(' [expression_list] ')'] ':' suite

# Type declaration (type alias)
type_declaration ::= 'type' identifier '=' type_expression
```

After the first positional parameter with a default, all later positional parameters need defaults,
even across `/`. A bare `*` must introduce at least one named keyword-only parameter. Keyword-only
parameters can be required even after a default. A `**kwargs` parameter must be last.

```python
def collect(a: int = 1, /, b: int = 2, *, c: int = 3, d: int, **kw: int) -> None:
    pass
```

## 4. Simple Statements

```ebnf
# Expression statement
expression_statement ::= expression

# Assignment statement
assignment_statement ::= (target_list '=' )+ expression

target_list ::= target {',' target} [',']

target ::= identifier | attributeref | subscription

# One annotated target, optionally initialized
annotated_assignment_statement ::= annotated_target ':' type_annotation ['=' expression]
annotated_target ::= target | '(' annotated_target ')'

# Augmented assignment
augmented_assignment_statement ::= target augop expression

augop ::= '+=' | '-=' | '*=' | '/=' | '//=' | '%=' | '**=' |
         '>>=' | '<<=' | '&=' | '^=' | '|=' | '@='

# Pass statement
pass_statement ::= 'pass'

# Delete statement
del_statement ::= 'del' deletion_targets
deletion_targets ::= deletion_target {',' deletion_target} [',']
deletion_target ::= target | '(' [deletion_targets] ')' | '[' [deletion_targets] ']'

# Assert statement
assert_statement ::= 'assert' expression [',' expression]

# Global statement
global_statement ::= 'global' identifier {',' identifier}

# Nonlocal statement
nonlocal_statement ::= 'nonlocal' identifier {',' identifier}

# Return statement
return_statement ::= 'return' [expression_list]

# Break and continue statements
break_statement ::= 'break'
continue_statement ::= 'continue'

# Raise statement
raise_statement ::= 'raise' [expression ['from' expression]]

# Yield statement
yield_statement ::= yield_expression
```

An annotation applies to one name, attribute or subscription, not an unpacking pattern. For example,
`obj.value: int = 42` and `items[index]: int` are valid syntax. The latter does not store a value.
Whether an attribute exists is a [class typing rule](SPECIFICATION.md#34-class-types).

Each `del` target must be a name, attribute or subscription, possibly inside a tuple or list.
`del f().value` deletes an attribute, while `del f()` attempts to delete a call result and is
invalid. Starred deletion targets are not allowed.

## 5. Compound Statements

```ebnf
# If statement
if_statement ::= 'if' expression ':' suite {'elif' expression ':' suite} ['else' ':' suite]

# While statement
while_statement ::= 'while' expression ':' suite ['else' ':' suite]

# For statement
for_statement ::= 'for' target_list 'in' expression_list ':' suite ['else' ':' suite]

# With statement
with_statement ::= 'with' with_item {',' with_item} ':' suite

with_item ::= expression ['as' target]

# Try statement
try_statement ::= 'try' ':' suite
                  ((except_clause ':' suite) {(except_clause ':' suite)}
                  ['else' ':' suite] ['finally' ':' suite] |
                  'finally' ':' suite)

except_clause ::= 'except' [expression ['as' identifier]]

# Match statement
match_statement ::= 'match' expression ':' NEWLINE INDENT case_block {case_block} DEDENT

case_block ::= 'case' pattern [guard] ':' suite

guard ::= 'if' expression

# Async statements
async_for_statement ::= 'async' 'for' target_list 'in' expression_list ':' suite ['else' ':' suite]

async_with_statement ::= 'async' 'with' with_item {',' with_item} ':' suite
```

The parser diagnoses `except*` at the star. Exception group handlers are not yet represented in the
AST and cannot be treated as ordinary `except` clauses.

## 6. Expressions

```ebnf
# Expression hierarchy (in order of increasing precedence)
expression ::= conditional_expression

# Conditional expression (ternary)
conditional_expression ::= or_expression ['if' or_expression 'else' expression]

# Logical OR
or_expression ::= and_expression {'or' and_expression}

# Logical AND
and_expression ::= not_expression {'and' not_expression}

# Logical NOT
not_expression ::= 'not' not_expression | comparison

# Comparison operators
comparison ::= bitwise_or {comp_operator bitwise_or}

comp_operator ::= '<' | '>' | '==' | '>=' | '<=' | '!=' | 'in' | 'not' 'in' | 'is' | 'is' 'not'

# Bitwise OR
bitwise_or ::= bitwise_xor {'|' bitwise_xor}

# Bitwise XOR
bitwise_xor ::= bitwise_and {'^' bitwise_and}

# Bitwise AND
bitwise_and ::= shift_expr {'&' shift_expr}

# Shift operations
shift_expr ::= arith_expr {('<<'|'>>') arith_expr}

# Addition and subtraction
arith_expr ::= term {('+'|'-') term}

# Multiplication, division, etc.
term ::= factor {('*'|'/'|'%'|'//') factor}

# Factor (unary operations)
factor ::= ('+'|'-'|'~') factor | power

# Exponentiation
power ::= (primary | await_expr) ['**' factor]

# Primary expressions
primary ::= atom | attributeref | subscription | call

# Atoms (basic elements)
atom ::= identifier | literal | enclosure

# Literals
literal ::= string_literal | bytes_literal | numeric_literal | boolean_literal | none_literal

# String literals
string_literal ::= text_part {text_part} | FORMATTED_STRING | MULTILINE_FORMATTED_STRING
                  | TEMPLATE_STRING | MULTILINE_TEMPLATE_STRING
text_part ::= STRING | RAW_STRING | MULTILINE_STRING

# Bytes literals
bytes_literal ::= bytes_part {bytes_part}
bytes_part ::= BYTES | MULTILINE_BYTES

# Numeric literals
numeric_literal ::= INT | FLOAT | IMAGINARY | HEX | BINARY | OCTAL

# Boolean literals
boolean_literal ::= 'True' | 'False'

# None literal
none_literal ::= 'None'

# Enclosures (groupings, lists, dicts, sets)
enclosure ::= parenth_form | list_display | dict_display | set_display

# Parenthesized forms (including tuples)
parenth_form ::= '(' [expression_list] ')'

# Expression list (used in various contexts)
expression_list ::= expression {',' expression} [',']

# List displays
list_display ::= '[' [expression_list | comprehension] ']'

# Dictionary displays
dict_display ::= '{' [key_datum_list | dict_comprehension] '}'
key_datum_list ::= key_datum {',' key_datum} [',']
key_datum ::= expression ':' expression

# Set displays
set_display ::= '{' [expression_list | comprehension] '}'

# Comprehensions (list, dict, set)
comprehension ::= expression comp_for
dict_comprehension ::= key_datum comp_for
comp_for ::= ['async'] 'for' target_list 'in' or_expression [comp_iter]
comp_iter ::= comp_for | comp_if
comp_if ::= 'if' or_expression [comp_iter]

# Attribute reference, subscription, slicing
attributeref ::= primary '.' identifier
subscription ::= primary '[' subscript {',' subscript} [','] ']'
subscript ::= expression | '*' expression | slice
slice ::= [expression] ':' [expression] [':' [expression]]

# Function calls
call ::= primary '(' [argument_list | generator_argument] ')'
argument_list ::= argument {',' argument} [',']
argument ::= expression | '*' expression | identifier '=' expression | '**' expression
generator_argument ::= ['*'] expression comp_for

# Special expressions
lambda_expr ::= 'lambda' [parameter_list] ':' expression
await_expr ::= 'await' primary
yield_expr ::= 'yield' [expression_list | 'from' expression]
```

A comma or a starred index makes the subscript a tuple. For example, `a[i]` uses `i` directly, while
`a[i,]` and `a[*indices]` use tuples. Each dimension may be a slice, as in `a[:, 1:4:2]`.

Ordinary positional arguments must precede named arguments and `**` unpacking. Iterable unpacking
with `*` can follow a named argument but not `**`. For example, `f(x=1, *items, **options, y=2)` is
valid; `f(x=1, 2)` and `f(**options, *items)` are not. A generator without its own parentheses must
be the only argument, as in `sum(value for value in values)`.

`**` associates to the right. A unary sign on its left applies to the entire power (`-a ** b` means
`-(a ** b)`), while its exponent can itself be signed (`a ** -b`). In an async function,
`await f().x ** n` means `(await f().x) ** n`.

`not` applies to a comparison before `and` or `or` combines operands. For example,
`not a in b and c` means `(not (a in b)) and c`. A tighter operator requires parentheses around a
negated operand, as in `a == (not b)`.

The grammar describes chained comparisons, but the parser currently reports an error at the second
operator. `a < f() <= c` must evaluate `f()` only once and skip `c` if the first comparison fails.
An explicitly grouped comparison such as `(a < f()) <= c` has a different meaning.

A dictionary entry requires both a key and a value. Neither operand may start with a bare `*`. The
parser currently diagnoses dictionary unpacking (`{**mapping}` and `{**m for m in maps}`) rather
than treating it as a set operation. A single `*` can still unpack set elements.

Decimal integers may have multiple leading zeros only when the entire value is zero. `00` is valid,
but `01` is not. This restriction does not apply to floating-point literals.

Adjacent ordinary text literals or adjacent bytes literals must share a logical line. A physical
newline inside a short literal requires a preceding unescaped backslash. Triple-quoted literals can
span physical lines. See [literal values](SPECIFICATION.md#31-basic-types) for escape handling.

## 7. Patterns (for match statements)

```ebnf
# Alternatives bind more tightly than the optional capture
pattern ::= or_pattern ['as' capture_name]
or_pattern ::= closed_pattern {'|' closed_pattern}
closed_pattern ::= literal_pattern | identifier_pattern | wildcard_pattern |
                   sequence_pattern | mapping_pattern | class_pattern | '(' pattern ')'

literal_pattern ::= ['+' | '-'] numeric_literal | string_literal | bytes_literal |
                    boolean_literal | none_literal
identifier_pattern ::= capture_name
capture_name ::= identifier  # excludes '_'
wildcard_pattern ::= '_'

# A comma distinguishes a singleton tuple pattern from grouping
sequence_pattern ::= '[' [sequence_items] ']' |
                     '(' [sequence_item ',' [sequence_items]] ')'
sequence_items ::= sequence_item {',' sequence_item} [',']
sequence_item ::= pattern | '*' (capture_name | '_')

# A mapping may end with a named rest capture
mapping_pattern ::= '{' [mapping_items [',']] '}'
mapping_items ::= key_pattern {',' key_pattern} [',' double_star_pattern] | double_star_pattern
key_pattern ::= (literal_pattern | dotted_key) ':' pattern
dotted_key ::= identifier '.' identifier {'.' identifier}
double_star_pattern ::= '**' capture_name

# Class pattern (match by class with attribute patterns)
class_pattern ::= name '(' [pattern_arguments] ')'

# Pattern arguments
pattern_arguments ::= positional_patterns [',' keyword_patterns] [',']
                    | keyword_patterns [',']

positional_patterns ::= pattern {',' pattern}
keyword_patterns ::= keyword_pattern {',' keyword_pattern}
keyword_pattern ::= identifier '=' pattern
```

In `case 1 | 2 as n if ready:`, `n` captures either alternative. The guard belongs to the case, not
the literal. A sequence may contain at most one starred capture. A mapping key can be a literal or a
qualified name such as `Keys.id`, but not a bare variable or an arbitrary expression.

## 8. Type Annotations

```ebnf
# Type annotation (used in various contexts)
type_annotation ::= type_expression

# Type expression
type_expression ::= simple_type
                  | generic_type
                  | callable_type
                  | tuple_type
                  | union_type
                  | literal_type

# Simple type (a named type)
simple_type ::= identifier

# Generic type (e.g., List[int])
generic_type ::= simple_type '[' type_expression {',' type_expression} ']'

# Union type (e.g., int | str)
union_type ::= type_expression '|' type_expression {'|' type_expression}

# Callable type (e.g., Callable[[int, str], bool])
callable_type ::= 'Callable' '[' '[' [type_expression {',' type_expression}] ']' ',' type_expression ']'

# Tuple type (e.g., tuple[int, str])
tuple_type ::= 'tuple' '[' [type_expression {',' type_expression}] ']'

# Literal type (e.g., Literal["red", "green", "blue"])
literal_type ::= 'Literal' '[' literal {',' literal} ']'
```

## 9. Lexical Elements

```ebnf
# Identifiers
identifier ::= (letter | '_') (letter | digit | '_')*

# Keywords - these are reserved words that cannot be used as identifiers
keyword ::= 'False' | 'None' | 'True' | 'and' | 'as' | 'assert' | 'async' | 'await' |
            'break' | 'class' | 'continue' | 'def' | 'del' | 'elif' | 'else' |
            'except' | 'finally' | 'for' | 'from' | 'global' | 'if' | 'import' |
            'in' | 'is' | 'lambda' | 'nonlocal' | 'not' | 'or' | 'pass' |
            'raise' | 'return' | 'try' | 'while' | 'with' | 'yield' |
            'match' | 'case' | 'type'

# String literals
STRING ::= '"' {character - '"'} '"' | "'" {character - "'"} "'"

# Multiline string literals
MULTILINE_STRING ::= '"""' {character} '"""' | "'''" {character} "'''"

# Formatted string literals
FORMATTED_STRING ::= 'f' STRING
MULTILINE_FORMATTED_STRING ::= 'f' MULTILINE_STRING

# Template string literals (Typhon extension)
TEMPLATE_STRING ::= 't' STRING
MULTILINE_TEMPLATE_STRING ::= 't' MULTILINE_STRING

# Bytes literals
BYTES ::= 'b' STRING
MULTILINE_BYTES ::= 'b' MULTILINE_STRING

# Integer literals
INT ::= digit {digit | '_'}

# Hexadecimal literals
HEX ::= '0' ('x'|'X') hexdigit {hexdigit | '_'}

# Binary literals
BINARY ::= '0' ('b'|'B') ('0'|'1') {('0'|'1') | '_'}

# Octal literals
OCTAL ::= '0' ('o'|'O') octdigit {octdigit | '_'}

# Float literals
FLOAT ::= digit {digit | '_'} '.' {digit | '_'} [exponent]
          | digit {digit | '_'} exponent

exponent ::= ('e'|'E') ['+'|'-'] digit {digit | '_'}

# Imaginary literals
IMAGINARY ::= (INT | FLOAT) 'j'

# Operators
operator ::= '+' | '-' | '*' | '/' | '//' | '%' | '**' | '<<' | '>>' | '&' | '|' | '^' | '~' |
             ':=' | '<' | '>' | '<=' | '>=' | '==' | '!=' | '@'

# Delimiters
delimiter ::= '(' | ')' | '[' | ']' | '{' | '}' | ',' | ':' | '.' | ';' | '@' | '=' |
              '+=' | '-=' | '*=' | '/=' | '//=' | '%=' | '**=' |
              '<<=' | '>>=' | '&=' | '|=' | '^=' | '@='

# Indentation tokens (synthetic)
INDENT ::= <increased indentation>
DEDENT ::= <decreased indentation>
NEWLINE ::= <end of line>
```
