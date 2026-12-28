(line_comment) @annotation

(spec_header
  "spec" @context
  "module" @context
  module: (_) @name) @item

(policy_block
  "policy" @name) @item

(struct_declaration
  (visibility)? @context
  "struct" @context
  name: (type_identifier) @name) @item

(struct_field
  (visibility)? @context
  name: (identifier) @name) @item

(enum_declaration
  (visibility)? @context
  "enum" @context
  name: (type_identifier) @name) @item

(enum_variant
  name: (type_identifier) @name) @item

(trait_declaration
  (visibility)? @context
  "trait" @context
  name: (type_identifier) @name) @item

(function_declaration
  (visibility)? @context
  "fun" @context
  name: (identifier) @name) @item

(invariant_declaration
  "invariant" @context
  target: (_) @name) @item

(gen_declaration
  "gen" @context
  target: (_) @name) @item

(spec_function_declaration
  (visibility)? @context
  "fun" @context
  name: (_) @name) @item

(machine_declaration
  "machine" @context
  name: (type_identifier) @name
  "for" @context
  target: (_) @context) @item

(machine_action
  name: (identifier) @name) @item
