# Clues By Sam Solver

A Rust program that will solve the [Clues By Sam](https://cluesbysam.com/) puzzle.

Each possible solution is modelled as a 20-bit number (though `u32` is used to align with normal numeric types).
The grid is turned into a 20-bit number by assigning bit values as Innocent=0 and Criminal=1 in row-major order.
Thus the clues (and previous deductions) put constraints on the binary form of the number.

Deductions are made by checking which of the `2^20` possible states meet the known constraints.
Of the numbers that remain, some bits (corresponding to cells in the grid) will always have the
same value, thus revealing new cells as either Innocent or Criminal.

The clues must be entered manually by the user following a DSL that is meant to encode the possible clues.
Internally this DSL is used to interpret the constraints as bitwise constraints.
