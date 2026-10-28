import re
import lib
import sys
from functools import cache
from collections import namedtuple
from itertools import combinations
from functools import reduce

Machine = namedtuple('Machine', ["lights", "buttons", "joltages"])

def parse(line):

    pattern = r"\[(?P<lights>[.#]+)\] (?P<buttons>[\d,\(\) ]+) \{(?P<joltages>[\d,]+)\}"
    m = re.match(pattern, line)

    lights_str = m["lights"]
    lights = tuple(int(c  == "#")for c in lights_str)

    size = len(lights)

    buttons_re = r"\((?P<button>\d+(,\d+)*)\)"
    buttons_str = m["buttons"]
    buttons_map = [set(map(int, b["button"].split(","))) for b in re.finditer(buttons_re, buttons_str)]
    buttons = [tuple(int(i in b) for i in range(size)) for b in buttons_map]

    joltages_str = m["joltages"]
    joltages = tuple(map(int, joltages_str.split(",")))

    return Machine(lights, buttons, joltages)

def part1(buttons: list[tuple[int, ...]], lights: tuple[int, ...]) -> int:
    empty = (0,) * len(buttons[0])
    for r in range(len(buttons) + 1):
        for selection in combinations(buttons, r):
            if lights == reduce(lambda a, b: tuple(x ^ y for x, y in zip(a,b)), selection, empty):
                return r

def pivot(tableau, basis, row, col):
    """Perform pivoting around element (row, col)."""
    pivot_val = tableau[row][col]
    tableau[row] = [x / pivot_val for x in tableau[row]]
    for r in range(len(tableau)):
        if r != row:
            factor = tableau[r][col]
            tableau[r] = [tableau[r][c] - factor * tableau[row][c] for c in range(len(tableau[r]))]

    basis[row] = col # update basis: variable entering replaces leaving

def div(a, b):
    if a > 0:
        return a / b if b > 0 else float('inf')
    else:
        return a / b if b < 0 else float('inf')

def simplex(c, A, b):
    """
    Solves LP problems:
        Maximize: c^T x
        Subject to: A x <= b, x >= 0

    Parameters:
        c : list (objective coefficients)
        A : list of lists (constraint coefficients)
        b : list (RHS values)

    Returns:
        (optimal_value, solution_vector)
    """

    m = len(A) # constraints
    n = len(A[0]) # variables

    # Build initial tableau with slack variables and maximum
    # tableau = constraints + slack + RHS
    tableau = [A[i] + [1.0 * (i == j) for j in range(m)] + [b[i]] for i in range(m)]
    tableau.append(c + [0.0]*m + [0.0])
    basis = list(range(n, n+m))

    line = 0
    while True:

        # Step 0: pick negative RHS or optimize constraint, only in the beginning
        line = next((i for i in range(m) if tableau[i][-1] < 0.0), -1) if line >= 0 else -1

        # Step 1: Find entering variable (most negative in objective row)
        col = min(range(n+m), key=lambda i: tableau[line][i])
        if tableau[line][col] >= 0.0:
            if line >= 0:
                raise Exception("Not satisfiable") # cannot eliminate negative RHS
            else:
                break # optimal reached

        # Step 2: Find leaving variable (minimum ratio test)
        ratios = [div(tableau[i][-1], tableau[i][col]) for i in range(m)]
        row = min(range(m), key=lambda i: ratios[i])
        if ratios[row] == float('inf'):
            raise Exception("Unbounded problem")

        # Step 3: Pivot
        pivot(tableau, basis, row, col)

    # Extract solution
    solution = [0.0] * n
    for i in range(m):
        if basis[i] < n: # only original variables
            solution[basis[i]] = tableau[i][-1]
    optimal_value = tableau[-1][-1]

    return optimal_value, solution

def part2s(buttons: list[set[int]], joltages: list[int]):

    c = [1.0] * len(buttons)
    A = [[-1.0 if j in b else 0.0 for b in buttons] for j in range(len(joltages))]
    b = [-float(j) for j in joltages]

    optimal_value, solution = simplex(c, A, b)
    return round(-optimal_value)

def combine(buttons: list[tuple[int, ...]]) -> dict[tuple[int, ...], int]:
    result = {}

    empty = (0,) * len(buttons[0])
    for r in range(len(buttons) + 1):
        for selection in combinations(buttons, r):
            pattern = reduce(lambda a, b: tuple(x + y for x, y in zip(a,b)), selection, empty)
            result.setdefault(pattern, r)

    return result

def part2b(buttons: list[tuple[int, ...]], joltages: tuple[int, ...]) -> int:
    costs = combine(buttons)

    @cache
    def solve(target: tuple[int, ...]) -> int:
        if max(target) == 0:
            return 0

        result = sys.maxsize
        for pattern, cost in costs.items():
            if cost < result and all(a <= b and a & 1 == b & 1 for a, b in zip(pattern, target)):
                next = tuple((b - a) // 2 for a, b in zip(pattern, target))
                result = min(result, 2 * solve(next) + cost)

        return result

    return solve(joltages)

def main():
    lines = lib.read_lines()
    machines = [parse(line) for line in lines]

    result1 = sum(part1(machine.buttons, machine.lights) for machine in machines)
    print(result1)

    result2 = sum(part2b(machine.buttons, machine.joltages) for machine in machines)
    print(result2)

if __name__ == "__main__":
    main()
