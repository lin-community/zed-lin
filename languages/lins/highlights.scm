; Comments
(line_comment) @comment
((line_comment) @comment.doc
  (#match? @comment.doc "^///([^/]|$)"))
((line_comment) @comment.doc
  (#match? @comment.doc "^//!"))
(block_comment) @comment

; General keywords
[
  "if"
  "else"
  "in"
  "match"
  "return"
  "break"
  "continue"
  "try"
] @keyword.control

[
  "fun"
  "struct"
  "enum"
  "trait"
  "import"
  "where"
  "dyn"
  "as"
  "unsafe"
] @keyword

[
  "pub"
  "internal"
  "let"
  "var"
  "const"
] @keyword.modifier

; Spec header & contract keywords (placed after general keywords to take precedence)
(spec_header
  "spec" @keyword
  "module" @keyword)

(spec_header
  module: (module_path
    (identifier) @module))

(policy_block
  "policy" @keyword)

(policy_rule
  action: _ @keyword.control)

(policy_call
  "call" @keyword.control)

(policy_import
  "import" @keyword.control)

(capability) @constant.builtin

(invariant_declaration
  "invariant" @keyword)

(gen_declaration
  "gen" @keyword)

(machine_declaration
  "machine" @keyword
  "for" @keyword)

(instantiate_clause
  "instantiate" @keyword.control)

(domain_block
  "domain" @keyword.control)

(requires_block
  "requires" @keyword.control)

(ensures_block
  "ensures" @keyword.control)

(examples_block
  "examples" @keyword.control)

(machine_init
  "init" @keyword.control)

(machine_state
  "state" @keyword.control)

(machine_initial
  "initial" @keyword.control)

(machine_terminal
  "terminal" @keyword.control)

(machine_actions
  "actions" @keyword.control)

(machine_action
  "when" @keyword.control)

(example_expect
  "where" @keyword.control)

(self) @variable.builtin
(self_parameter) @variable.builtin

; Literals
(boolean_literal) @constant.builtin
(integer_literal) @number
(float_literal) @number.float
(char_literal) @character
(byte_literal) @character
(string_literal) @string
(raw_string_literal) @string
(multiline_string_literal) @string
(byte_string_literal) @string
(escape_sequence) @string.escape

(string_interpolation
  "${" @punctuation.special
  "}" @punctuation.special)

; Types
(type_identifier) @type
((type_identifier) @type.builtin
  (#match? @type.builtin "^(I8|I16|I32|I64|I128|ISize|U8|U16|U32|U64|U128|USize|F16|F32|F64|Bool|Char|String|Unit|Self|BuildTarget|CVoid|CChar|CShort|CUShort|CInt|CUInt|CLong|CULong|CLongLong|CULongLong|CSize|CSSize|Ptr|CFunc|Array|List|Slice|Seq|Map|Set|Option|Result|StringBuilder|Task|Channel|Sender|Receiver|Mutex|Any|TypeInfo)$"))

(type_path
  (scoped_type_identifier
    (identifier) @type))

; Declarations
(struct_declaration
  name: (type_identifier) @type.definition)

(enum_declaration
  name: (type_identifier) @type.definition)

(trait_declaration
  name: (type_identifier) @type.definition)

(machine_declaration
  name: (type_identifier) @type.definition)

(const_declaration
  name: (identifier) @constant)

(function_declaration
  name: (identifier) @function)

(spec_function_declaration
  name: (identifier) @function)

(spec_method_name
  owner: (type_identifier) @type
  method: (identifier) @function)

(spec_method_name
  owner: (spec_method_name
    method: (identifier) @type)
  method: (identifier) @function)

(machine_action
  name: (identifier) @function)

(struct_field
  name: (identifier) @property)

(enum_variant
  name: (type_identifier) @constant)

(variant_ref
  variant: (identifier) @constant)

(variant_pattern
  variant: (identifier) @constant)

(parameter
  name: (identifier) @variable.parameter)

(lambda_parameter
  name: (identifier) @variable.parameter)

(arrow_lambda_expression
  parameter: (identifier) @variable.parameter)

(gen_declaration
  seed: (identifier) @variable.parameter)

(ensures_block
  result: (identifier) @variable.parameter)

(machine_init
  seed: (identifier) @variable.parameter)

(machine_state
  receiver: (identifier) @variable.parameter)

; Calls & field access
(call_expression
  function: (identifier) @function.call)

((call_expression
  function: (identifier) @keyword.control)
  (#eq? @keyword.control "old"))

(call_expression
  function: (field_expression
    field: (identifier) @function.method.call))

(trailing_call_expression
  function: (identifier) @function.call)

(trailing_call_expression
  function: (field_expression
    field: (identifier) @function.method.call))

(field_expression
  field: (identifier) @property)

(enum_shorthand
  variant: (identifier) @constant)

(field_initializer
  name: (identifier) @property)

; Imports
(import_path (identifier) @module)
(import_declaration alias: (identifier) @module)

; Operators & punctuation
[
  "->"
  "=>"
  "=="
  "!="
  "<="
  ">="
  "&&"
  "||"
  "??"
  "+="
  "-="
  "*="
  "/="
  "%="
  "&="
  "|="
  "^="
  "<<="
  ">>="
  "..="
  ".."
  "?."
  "?["
  "+"
  "-"
  "*"
  "/"
  "%"
  "="
  "<"
  ">"
  "!"
  "&"
  "|"
  "^"
  "~"
  "?"
] @operator

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
  ".("
  ".{"
] @punctuation.bracket

[
  ","
  ";"
  ":"
  "."
] @punctuation.delimiter
