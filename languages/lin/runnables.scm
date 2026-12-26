; Runnable main entrypoint
(
  (function_declaration
    name: (identifier) @run)
  (#eq? @run "Main")
  (#set! tag lin-main)
)

; Runnable @Test functions
(
  (function_declaration
    (attribute_list
      (attribute
        name: (attribute_path
          (identifier) @_attr)))
    name: (identifier) @run)
  (#eq? @_attr "Test")
  (#set! tag lin-test)
)

; Runnable @Bench functions
(
  (function_declaration
    (attribute_list
      (attribute
        name: (attribute_path
          (identifier) @_attr)))
    name: (identifier) @run)
  (#eq? @_attr "Bench")
  (#set! tag lin-bench)
)
