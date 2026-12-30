---
title: Expression Parsing
volume: stacks
slug: stacks/expression-parsing
summary: Evaluate infix and postfix expressions with stacks and operator precedence rules.
est_minutes: 18
advanced: false
---

## Why Expression Parsing Needs Stacks

Arithmetic written by humans is infix: operators sit between operands, and
meaning depends on precedence and parentheses. `3 + 5 * 2` is 13, not 16,
because multiplication binds tighter. `(3 + 5) * 2` is 16 because parentheses
override that order. A machine evaluating left to right cannot simply apply
each operator as it appears; it must postpone operators until it knows whether
a higher-precedence operation is coming.

Postfix (reverse Polish) notation removes the ambiguity by placing each
operator after its operands: `3 5 2 * +` evaluates with one value stack, no
parentheses, and no precedence table. Converting infix to postfix, or
evaluating infix directly with two stacks, is the classic use of a stack to
suspend work and resume it in the right order.

## Visual: Evaluating `3+5*2-4` With Two Stacks

:::visualizer kind=array_1d title="Value stack while parsing an infix expression"
:::

The array bars are the value stack from bottom to top. Each step shows the
position in the expression in its variables and narration. When a number is
read, it is pushed onto the value stack. When an operator is read, the parser
first reduces any operators already waiting on the operator stack that have
greater or equal precedence.

Watch the moment the `-` arrives. Before it can be pushed, the pending `*`
reduces `5 * 2 = 10`, then the pending `+` reduces `3 + 10 = 13`, and only
then is `-` pushed. The final `4` is pushed, and at end of input the remaining
`-` computes `13 - 4 = 9`. The dashed comparison marks the two top operands
being combined.

## Brute Force: Repeatedly Find and Apply One Operator

One correct but slow approach is to scan the expression for the highest
precedence operation inside the innermost parentheses, compute it, and replace
that substring with its result, repeating until only a number remains. Each
round rescans the whole string and rewrites it.

```text
while expression contains an operator:
    find the rightmost parenthesized group with deepest nesting
    inside it (or across the whole string), locate the first * or /
    apply that binary operation and replace its text with the result
```

This is `O(n^2)` in the length of the expression because every reduction scans
the remaining text and shifts characters. It is also easy to get wrong around
unary signs, multi-digit numbers, and left associativity. The stack-based
approach avoids string rewriting entirely.

## Bottleneck: Rescanning Unresolved Operators

The repeated-scan method forgets what it already parsed, so the next operator
search must rediscover precedence and parenthesis boundaries from scratch. The
stack method keeps exactly that pending context. An operator stack holds the
operators whose operands are not yet fully available, in strictly increasing
precedence from bottom to top once equal precedence is reduced eagerly. A value
stack holds computed numbers and partial results.

Precedence rules are compact. `+` and `-` have level 1, `*` and `/` have level
2. When a new operator arrives, pop and apply operators on the operator stack
until the top is an opening parenthesis or has strictly lower precedence than
the new operator. Using `>=` instead of `>` makes equal operators reduce left
to right, which is why `20 / 3 / 2` means `(20 / 3) / 2 = 3`, not
`20 / (3 / 2) = 20`. Division truncates toward zero for integer operands.

## Optimal: Shunting-Yard With Two Stacks

Scan the expression once character by character, skipping whitespace:

```text
for each token:
    number: push its value on values
    '(':    push on ops
    ')':    pop and apply ops until '('; discard '('
    operator op:
        while ops top is not '(' and prec(top) >= prec(op):
            apply top operator
        push op
after the scan:
    pop and apply every remaining operator (an unmatched '(' is an error)
```

An `apply` pops the right operand first and then the left operand, computes
`left op right`, checks division by zero, and pushes the result. Because each
character is processed once and each operator is pushed and popped once, the
time is `O(n)` and the two stacks use at most `O(n)` space. The same machinery
can emit postfix tokens instead of numbers: output the number immediately, and
append the operator whenever it is popped. Evaluating postfix is then a single
value-stack loop: numbers push, an operator pops two and pushes the result.

## Code in Four Languages

Each snippet reads one line containing an infix expression with non-negative
integer literals, whitespace, `+`, `-`, `*`, `/`, and parentheses. Empty or
whitespace-only input evaluates to `0`. Output is one integer on a line,
truncating division toward zero; malformed input or division by zero prints
`error`.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` values and
  `std::vector<char>` operators with a helper `apply_op`.
- **C17** (`solution.c`): two `malloc` arrays sized to the line buffer, a
  `vtop`/`otop` pair of counts, and one cleanup path on every exit.
- **Python 3.12+** (`solution.py`): typed helper functions; integer division
  converts the sign explicitly because Python's `//` floors negative values.
- **Java** (`Solution.java`): primitive `long[]` and `char[]` stacks with
  `applyOp` returning the updated top or `-1` on error.

The reduction loop in C++20 and Java:

C++20:

```cpp
while (ok && !ops.empty() && ops.back() != '(' &&
       precedence(ops.back()) >= precedence(c)) {
    char op = ops.back();
    ops.pop_back();
    if (!apply_op(values, op)) {
        ok = false;
    }
}
if (ok) {
    ops.push_back(c);
}
```

Java:

```java
while (ok && otop > 0 && ops[otop - 1] != '('
        && precedence(ops[otop - 1]) >= precedence(c)) {
    char op = ops[--otop];
    vtop = applyOp(values, vtop, op);
    if (vtop < 0) {
        ok = false;
    }
}
if (ok) {
    ops[otop++] = c;
}
```

Python's division needs an explicit truncation helper because `//` rounds
toward negative infinity:

```python
elif op == "/":
    if right == 0:
        return False
    quotient = abs(left) // abs(right)
    combined = quotient if (left >= 0) == (right >= 0) else -quotient
```

C17 records both stacks and the error flag in local variables:

```c
while (ok && otop > 0 && ops[otop - 1] != '(' &&
       precedence(ops[otop - 1]) >= precedence(c)) {
    char op = ops[--otop];
    if (!apply_op(op, values, &vtop)) {
        ok = false;
    }
}
if (ok) {
    ops[otop++] = c;
}
```

## Dry Run: `3+5*2-4`

1. Read `3`: push value `3`. Values `[3]`, ops `[]`.
2. Read `+`: ops empty, so push `+`. Values `[3]`, ops `['+']`.
3. Read `5`: push `5`. Values `[3, 5]`, ops `['+']`.
4. Read `*`: top is `+` with precedence 1, lower than `*`'s 2, so do not
   reduce; push `*`. Values `[3, 5]`, ops `['+', '*']`.
5. Read `2`: push `2`. Values `[3, 5, 2]`, ops `['+', '*']`.
6. Read `-`: top `*` has precedence 2 >= 1, so pop and apply: `5 * 2 = 10`.
   Values `[3, 10]`, ops `['+']`. Now top `+` has precedence 1 >= 1, so pop and
   apply: `3 + 10 = 13`. Values `[13]`, ops `[]`. Push `-`. Ops `['-']`.
7. Read `4`: push `4`. Values `[13, 4]`, ops `['-']`.
8. End of input: pop `-` and apply `13 - 4 = 9`. Values `[9]`.
9. Output: `9`.

Now try `(0 - 7) / 2`: the parentheses force `0 - 7 = -7` before the division,
and `-7 / 2` truncates toward zero to `-3`. In Python, floor division would
give `-4`, which is why the explicit sign handling matters.

## Proof: Correctness of Shunting-Yard Evaluation

:::proof title="Reductions preserve the expression's value"
Represent the parser state as the unfinished prefix of the expression: the
value stack holds computed operands `v0, v1, ..., vk` and the operator stack
holds pending operators `o0, ..., om`. The invariant is that combining the
values in order with the pending operators according to precedence yields the
same value as evaluating the original prefix, and that operator precedence in
the stack is strictly increasing from bottom to top with no left-associative
pair out of order.

Numbers extend the value stack without changing meaning. Opening parentheses
create a barrier: no operator below `(` is applied until a matching `)` is
seen, which matches the parenthesized subexpression being evaluated first.

When a new operator `op` arrives, every pending operator on top with
precedence at least `prec(op)` is applied before `op` is pushed. Each applied
operator combines the two top operands in the correct left-right order because
`right` is popped first and `left` second. Applying an operator replaces the
two operand values by their exact result, so the represented value does not
change. Stopping when the top has lower precedence ensures that no
lower-precedence operator is applied before the higher-precedence operator
still waiting below it, which preserves the required evaluation order. On a
right parenthesis, reducing until `(` applies exactly the enclosed
subexpression, and discarding the marker removes the grouping without changing
the value. Reducing to `>=` handles left associativity correctly.

At end of input all remaining operators are applied from top to bottom; since
their precedence is strictly increasing downward, this is the required
reduction order. If the stacks end with exactly one value and no unmatched
parenthesis, that value equals the expression's value. Underflow, leftover
parentheses, stray characters, or division by zero trigger the explicit error
path instead of undefined behavior.
:::

## Edge Cases and Common Mistakes

:::callout title="Parser edge cases"
- **Left associativity.** Using `>` instead of `>=` makes `10 - 3 - 2` group as
  `10 - (3 - 2) = 9` instead of `5`, and changes division order.
- **Division truncation in Python.** `//` floors negative results, so
  `-7 // 2 == -4`. Truncate magnitude and apply the sign explicitly to get `-3`.
- **Pop order.** The top of the value stack is the right operand; popping
  left first swaps operands and breaks subtraction and division.
- **Unmatched parentheses.** A `)` with no `(` on the operator stack and a
  leftover `(` at end of input must be rejected, not silently ignored.
- **Division by zero.** Check the right operand before dividing; in C and C++
  dividing by zero is undefined behavior.
- **Empty expression.** A blank or whitespace-only line should print `0` rather
  than attempting to read a missing stack value.
- **Multi-digit numbers.** Accumulate the full number while digits continue;
  pushing each digit separately gives wrong results for values like `12`.
- **Spaces.** Skip whitespace everywhere except inside a number, where digits
  cannot contain spaces.
:::

## Practice

Explore the **Sheet** tab filter `stacks/expression-parsing` for calculator and
postfix problems, then try:

- Run all eight cases in `tests.json`, including empty input, parentheses,
  precedence, left associativity, and negative truncation.
- Extend the snippets to output postfix notation for the same infix input and
  write a second evaluator that consumes the postfix form with one value stack.
- Add unary minus support, for example `-3 + 5`, deciding when a minus sign is
  unary by checking the previous token.
- Add an `error` test case for `7 / 0` and unmatched parentheses and verify all
  four languages agree.
- Evaluate postfix expressions directly with a single stack and compare results
  against the infix evaluator on random expressions.
