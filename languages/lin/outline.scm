(line_comment) @annotation

(function_declaration
  (visibility)? @context
  "unsafe"? @context
  "fun" @context
  name: (identifier) @name) @item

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

(def_declaration
  "def" @context
  target: (_) @name) @item

(type_alias_declaration
  (visibility)? @context
  "type" @context
  name: (type_identifier) @name) @item

(const_declaration
  (visibility)? @context
  "const" @context
  name: (identifier) @name) @item

(global_var_declaration
  (visibility)? @context
  name: (identifier) @name) @item
