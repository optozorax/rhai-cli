# Rhai Cheat Sheet

All snippets are valid Rhai. Availability of some features depends on engine compile-time flags and host-registered APIs.

## Hello

```rhai
let name = "world";
print(`Hello, ${name}!`);
````

* Statement-based.
* Block value = value of last statement.
* Runtime typing, no implicit casts.
* Host decides which functions/types/modules exist.

## Values & Types

| Type       | Examples                 | `type_of()`       | Notes                                       |   |         |
| ---------- | ------------------------ | ----------------- | ------------------------------------------- | - | ------- |
| Integer    | `0`, `-1`, `42`, `0xFF`  | `"i64"` / `"i32"` | `INT` type; often `i64`, optionally `i32`.  |   |         |
| Float      | `1.0`, `-3.14`, `2e-3`   | `"f64"` / `"f32"` | Disabled with `no_float`.                   |   |         |
| Decimal    | `decimal(1.23)`          | `"decimal"`       | Requires `decimal` feature.                 |   |         |
| Bool       | `true`, `false`          | `"bool"`          | Operators: `&&`, `                          |   | `, `!`. |
| Char       | `'a'`, `'#'`, `'\u2764'` | `"char"`          | Unicode scalar value.                       |   |         |
| String     | `"hello"`                | `"string"`        | Immutable. Backticks support interpolation. |   |         |
| Array      | `[1, 2, 3]`              | `"array"`         | Heterogeneous.                              |   |         |
| Map        | `#{ x: 1, y: 2 }`        | `"map"`           | String-keyed.                               |   |         |
| Blob       | `#[1, 2, 255]`           | `"blob"`          | `u8` bytes.                                 |   |         |
| Timestamp  | `now()`                  | `"timestamp"`     | Requires time support.                      |   |         |
| Fn pointer | `Fn("foo")`              | `"Fn"`            | Callable via `call` / `curry`.              |   |         |
| Dynamic    | any                      | actual type       | Internal catch-all value type.              |   |         |

* `type_of(x)` returns runtime type name.
* `to_string()` and interpolation use display formatting.
* Feature flags may disable language parts.

## Variables & Constants

```rhai
let x = 42;
let y;               // ()
const PI = 3.14159;
```

* `let`: mutable variable.
* Uninitialized `let` gets `()`.
* `const`: immutable, compile-time constant-foldable initializer.
* Identifier rules:

  * ASCII letters/digits/`_`
  * must contain a letter
  * must not start with digit after leading `_` are skipped
  * must not be a keyword

Shadowing:

```rhai
let x = 1;
{
    let x = 2;
    print(x);    // 2
}
print(x);        // 1
```

## Comments

```rhai
// line
/* block */
/// item doc
//! module/file doc
```

## Statements & Blocks

```rhai
let x = 40 + 2;

let y = {
    let tmp = 40;
    tmp + 2
};
```

* Statements usually end with `;`.
* Final statement in block may omit `;`.
* `if` / `while` / `for` / `loop` / `switch` forms ending in blocks may omit `;`.
* Block creates new scope.
* Block value = last statement, even if it ends with `;`.

## Keywords

| Category     | Keywords                                                                        |
| ------------ | ------------------------------------------------------------------------------- |
| Booleans     | `true`, `false`                                                                 |
| Bindings     | `let`, `const`, `global`                                                        |
| Control flow | `if`, `else`, `switch`, `do`, `while`, `loop`, `for`, `in`, `break`, `continue` |
| Functions    | `fn`, `private`, `return`, `this`, `is_def_fn`                                  |
| Errors       | `throw`, `try`, `catch`                                                         |
| Modules      | `import`, `export`, `as`                                                        |
| Dynamic      | `type_of`, `eval`, `is_def_var`, `is_shared`                                    |
| Special      | `Fn`, `call`, `curry`, `print`, `debug`                                         |

## Numbers & Operators

### Literals

```rhai
let a = 42;
let b = 0b1010;
let c = 0o755;
let d = 0xFF;
let f = 1.23e-4;
let big = 1_000_000;
```

### Arithmetic / comparison

```rhai
x + y;  x - y;  x * y;  x / y;  x % y;
x < y;  x <= y; x > y;  x >= y; x == y; x != y;
```

* Strongly typed.
* Integer division truncates toward zero.

### Assignment

```rhai
x += 2;
x -= 1;
x *= 2;
x /= 2;
x %= 2;
```

### Bitwise (integers)

```rhai
x & y; x | y; x ^ y;
!x;
x << n; x >> n;
```

### Logical (bools)

```rhai
a && b; a || b; !a;
```

* `&&` and `||` short-circuit.

### Null-coalescing `??`

```rhai
let value = maybe() ?? 42;
let x = map.foo ?? 0;

for v in list {
    total += calculate(v) ?? break;
}
```

* Returns left side unless it is `()`.
* Right side is lazy.
* RHS may be `break`, `continue`, `return`, `throw`.

## Strings & Interpolation

```rhai
let s1 = "hello";
let s2 = "hello\nworld";
let name = "Rhai";
let s3 = `Hello, ${name}!`;
```

* `"..."`: normal string with escapes.
* `` `...` ``: interpolation with `${expr}`.
* Strings are immutable.

Selected ops:

| Expr                        | Meaning              |
| --------------------------- | -------------------- |
| `"abc".len`                 | Unicode scalar count |
| `"abc" + "def"`             | Concatenate          |
| `"abc".pad(5, "_")`         | Pad                  |
| `"abc".to_upper()`          | Uppercase            |
| `"hello".find("ll")`        | Index or `-1`        |
| `"hello".substr(1, 3)`      | Substring            |
| `"hello".replace("l", "L")` | Replace              |

Chars:

```rhai
let ch = '❤';
let code = ch.to_int();
```

## Arrays

```rhai
let list = [1, 2, 3];
let mixed = [1, "two", true];

list[0];
list[-1];
list.len;
list.push(4);
```

* Zero-based.
* Negative indices count from end.
* OOB usually errors.
* Elements are heterogeneous.

Common ops:

| Expr                | Meaning     |
| ------------------- | ----------- |
| `list.len`          | Length      |
| `list.push(x)`      | Append      |
| `list.pop()`        | Pop last    |
| `list.insert(i, x)` | Insert      |
| `list.remove(i)`    | Remove      |
| `list.clear()`      | Clear       |
| `list += [4, 5]`    | Concatenate |

## Object Maps

```rhai
let point = #{ x: 1, "y": 2 };

point.x = 42;
let y = point["y"];

if "z" in point {
    print(point.z);
}
```

* String-keyed map.
* `map.key` == `map["key"]`.
* `map[key]` uses runtime key.
* Missing property usually errors unless engine auto-creates.

## BLOBs

```rhai
let data = #[0xDE, 0xAD, 0xBE, 0xEF];
data.len;
data[0] = 0xFF;
```

* Array of `u8`.
* Useful for binary data.

## JSON & Timestamps

```rhai
let obj = parse_json(`{ "x": 1, "y": 2 }`);
obj.x == 1;

let t = now();
let elapsed = elapsed_ms(t);
```

* `parse_json` is host-provided.
* JSON object -> map, array -> array, `null` -> `()`.
* `now()` returns current timestamp.

## Control Flow

### `if`

```rhai
if condition {
    do_something();
} else if other {
    do_other();
} else {
    fallback();
}

let max = if x > y { x } else { y };
```

* Condition must be bool.
* `if` is an expression.

### `switch`

```rhai
switch x {
    0          => print("zero"),
    1 | 2      => print("small"),
    3..=10     => print("medium"),
    _          => print("other"),
}
```

* Patterns: literals, ranges, `_`.
* `|` combines patterns.
* `switch` is an expression.

### Loops

```rhai
while cond {
    work();
}

loop {
    if done { break; }
}

do { work(); } while cond;
```

* `while`: test first.
* `do ... while`: test after first iteration.
* `loop`: infinite until `break` / `return`.

### `for` / `in`

```rhai
for x in 0..10 {
    print(x);
}

for item in array {
    print(item);
}

for key in map {
    print(key);
}
```

Iterable RHS can include:

* ranges
* arrays
* BLOBs
* strings
* maps (keys)
* host-registered iterables

## Error Handling

```rhai
throw "something went wrong";

let result = try {
    risky();
} catch (err) {
    print(`Error: ${err}`);
    "default"
};
```

* `throw expr`: abort with value.
* `try` returns block value on success.
* `catch (err)` receives thrown value.

## Functions & Methods

```rhai
fn add(x, y) {
    x + y
}

fn abs(x) {
    if x < 0 { -x } else { x }
}

let z = add(1, 2);
```

* Parameters are dynamically typed.
* `return expr;` exits early.
* Otherwise last statement is result.
* `private fn` hides from module exports.

Method syntax:

```rhai
fn length(s) { s.len }

let n = "hello".length();
```

* `value.method(args...)` desugars to `method(value, args...)`.

`this` example:

```rhai
fn inc(this) { this + 1 }
let x = 1.inc();
```

## Closures & Anonymous Functions

```rhai
let times_two = |x| x * 2;

let base = 10;
let add_base = |x| x + base;

let result = add_base(5);
```

* Syntax: `|params| expr`
* Captures are shared `Dynamic` values.
* Closures can be stored, passed, returned.

## Function Pointers & Currying

```rhai
let f = Fn("add");
let r = f.call(1, 2);

let plus_one = f.curry(1);
let three = plus_one.call(2);
```

* `Fn(name)`: pointer to global function.
* `call(args...)`: invoke.
* `curry(args...)`: partial application.

## Modules & Globals

```rhai
import "math" as math;

let x = math::sqrt(2);

export fn helper(x) { x * 2 }

global my_global = 42;
```

* `import "path" as name`
* `export` exposes script items for module use
* `global` makes exports visible without prefix if engine supports it

## Dynamic Typing

```rhai
let x = 1;
x = "now a string";

let t = type_of(x);   // "string"
```

* Variable type can change.
* `type_of(value)` returns runtime type name.
* Many APIs use `Dynamic`.

Shared values:

* Closures capture shared `Dynamic`.
* `is_shared(value)` tests sharing.

## Scope & Shadowing

```rhai
let x = 1;

if true {
    let x = 2;
    const PI = 3.14;
}

print(x);   // 1
```

* Each block introduces scope.
* Inner bindings do not escape.
* Shadowing is allowed.

## Debugging & Introspection

```rhai
print("hello");
debug(some_value);

let t = type_of(some_value);
print(`type: ${t}`);
```

* `print`: user-facing output
* `debug`: debug-oriented output
* `type_of`: runtime type string
* Use `try/catch`, `print`, `debug` for diagnosis.

## Standard Functions

Built-in packages provide most standard functions unless disabled.

### Numeric

* Predicates: `is_odd`, `is_even`, `is_zero`
* Sign/abs: `abs`, `sign`
* Min/max: `min`, `max`
* Trig: `sin`, `cos`, `tan`, `sinh`, `cosh`, `tanh`, `asin`, `acos`, `atan(v)`, `atan(x, y)`, `asinh`, `acosh`, `atanh`
* Root/exp: `sqrt`, `exp`
* Logs: `ln`, `log(x)`, `log(x, base)`
* Rounding: `floor`, `ceiling`, `round([digits])`, `int`, `fraction`
* Decimal rounding variants: `round_up`, `round_down`, `round_half_up`, `round_half_down`
* Conversions: `to_int`, `to_float`, `to_decimal`, `to_degrees`, `to_radians`
* Float tests: `is_nan`, `is_finite`, `is_infinite`
* Parsing: `parse_int([radix])`, `parse_float`, `parse_decimal`
* Formatting: `to_binary`, `to_octal`, `to_hex`
* Constants: `PI`, `E`

### Strings

* Size: `len`, `bytes`, `is_empty`
* Case: `to_upper`, `to_lower`, `make_upper`, `make_lower`
* Trim: `trim`
* Search: `contains`, `starts_with`, `ends_with`, `index_of(needle[, start])`
* Substrings: `sub_string(start, len)`, `sub_string(range)`, `crop(start[, len])`, `crop(range)`
* Split: `split(delim[, max])`, `split_rev(delim[, max])`
* Edit/build: `pad`, `append`, `remove`, `pop`, `clear`, `truncate`, `replace`
* Conversion: `to_blob`, `to_chars`
* Iteration: `chars(start[, len])`
* Compare: `min`, `max`

### Arrays

* Index/update: `get`, `set`, `insert`, `remove`
* Size: `len`, `is_empty`
* Add/remove: `push`, `pop`, `shift`, `chop`, `clear`
* Concatenate: `append`, `+`, `+=`
* Slice/resize: `extract(start[, len])`, `extract(range)`, `split`, `pad`, `truncate`
* Search: `contains`, `index_of`, `find`, `find_map`
* Dedup/zip: `dedup`, `zip`
* Higher-order: `for_each`, `map`, `filter`, `some`, `all`, `reduce`, `reduce_rev`
* Sorting: `sort()`, `sort(cmp)`

### BLOBs

* Construction: `blob(len?, value?)`
* Conversion: `to_array`, `as_string`
* Index/update: `get`, `set`, `insert`, `remove`
* Size/edit: `len`, `is_empty`, `clear`, `truncate`
* Add/concat: `push`, `append`, `+`, `+=`
* Slicing: `extract(start[, len])`, `extract(range)`, `split`, `drain`, `retain`, `splice`
* Compare: `==`, `!=`
* Parsing: `parse_le_int`, `parse_be_int`, `parse_le_float`, `parse_be_float`
* Writing: `write_le`, `write_be`, `write_utf8`, `write_ascii`

### Maps

* Index/update: `get`, `set`, `remove`
* Size/edit: `len()`, `is_empty`, `clear`
* Merge: `+=`, `mixin`, `+`, `fill_with`
* Compare: `==`, `!=`
* Membership: `contains`, `in`
* Keys/values: `keys`, `values`
* Filtering: `drain`, `retain`, `filter`
* JSON: `to_json`

### Ranges & Bit-fields

* Range props: `start`, `end`, `contains`, `is_empty`, `is_inclusive`, `is_exclusive`
* Range ctor: `range(start, end[, step])`
* Bits: `get_bit`, `set_bit`, `get_bits`, `set_bits`, `bits(start[, len])`, `bits(range)`

### Time

* Current time: `timestamp()`
* Elapsed: `ts.elapsed`
* Math: `ts + seconds`, `ts - seconds`, `ts += seconds`, `ts -= seconds`, `later_ts - earlier_ts`
* Sleep: `sleep(seconds)`

### Function pointers & metadata

* Pointer: `Fn("name")`
* Inspect: `fp.type_of()`, `fp.name`, `fp.is_anonymous`
* Call: `fp.call(args...)`
* Metadata: `get_fn_metadata_list([name[, params]])`

### Misc

* Output: `print(value)`, `debug(value)`
* Type info: `type_of(value)`
* Stringify: `to_string(value)`, `to_debug(value)`
* Eval: `eval(script)`
* Sharing: `is_shared(value)`
