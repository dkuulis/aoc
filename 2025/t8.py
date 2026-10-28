# Two-Phase Simplex Method with Artificial Variables
# Minimizes sum(x) subject to A x = B, x >= 0
# No external libraries

def two_phase_simplex(A, B):
    """
    A: list of lists, shape m x n
    B: list, shape m
    Returns (x_opt, obj_value)
    """
    m = len(A)
    n = len(A[0])

    # Build Phase I tableau: [A | I_art | B]
    tableau = []
    for i in range(m):
        row = A[i][:] + [0]*m + [B[i]]
        row[n+i] = 1  # artificial variable column
        tableau.append(row)

    # Objective row for Phase I: minimize sum(artificials)
    # Start as c = [0...0 | 1...1 | 0], then make consistent by subtracting each basic row.
    obj = [0]*(n+m) + [0]
    for i in range(m):
        obj[n+i] = 1
    # Each artificial variable is basic with cost 1, so reduced costs:
    # obj := obj - sum(rows)
    for i in range(m):
        for j in range(n+m+1):
            obj[j] -= tableau[i][j]
    tableau.append(obj)

    def pivot(tableau, pr, pc):
        piv = tableau[pr][pc]
        # Normalize pivot row
        tableau[pr] = [v / piv for v in tableau[pr]]
        # Eliminate pivot column from other rows
        for r in range(len(tableau)):
            if r == pr:
                continue
            factor = tableau[r][pc]
            if factor != 0:
                tableau[r] = [tableau[r][c] - factor * tableau[pr][c] for c in range(len(tableau[r]))]

    def choose_entering_minimization(obj_row, num_cols_no_rhs):
        # Entering column = most negative reduced cost (to decrease objective)
        entering = None
        min_val = 0
        for j in range(num_cols_no_rhs):
            if obj_row[j] < min_val - 1e-12:
                min_val = obj_row[j]
                entering = j
        return entering

    def choose_leaving(tableau, entering_col):
        # Minimum ratio test: RHS / a_ij for a_ij > 0
        best = None
        best_ratio = None
        for i in range(len(tableau)-1):
            a = tableau[i][entering_col]
            if a > 1e-12:
                ratio = tableau[i][-1] / a
                if ratio < -1e-12:
                    # negative RHS indicates infeasible row; skip
                    continue
                if best is None or ratio < best_ratio - 1e-12 or (abs(ratio - best_ratio) <= 1e-12 and i < best):
                    best = i
                    best_ratio = ratio
        return best

    def simplex_minimize(tableau, num_cols_no_rhs):
        # Iterate until all reduced costs >= 0
        while True:
            obj_row = tableau[-1]
            col = choose_entering_minimization(obj_row, num_cols_no_rhs)
            if col is None:
                break
            row = choose_leaving(tableau, col)
            if row is None:
                raise Exception("Unbounded (no valid leaving variable)")
            pivot(tableau, row, col)

    # Phase I
    simplex_minimize(tableau, n + m)

    # Check feasibility: objective should be ~0
    if tableau[-1][-1] > 1e-9:
        raise Exception("Infeasible: sum of artificials > 0")

    # Identify basic variables (columns forming identity) in current basis
    def basic_column_index(tableau, num_rows, num_cols_no_rhs):
        # Returns list of (row_index -> col_index) for basic columns present
        basics = {}
        for j in range(num_cols_no_rhs):
            col = [tableau[i][j] for i in range(num_rows)]
            ones = sum(1 for v in col if abs(v - 1) <= 1e-9)
            zeros = sum(1 for v in col if abs(v) <= 1e-9)
            if ones == 1 and zeros == num_rows - 1:
                r = col.index(1)
                basics[r] = j
        return basics

    basics_phase1 = basic_column_index(tableau, m, n + m)

    # Remove artificial columns; keep only original variables and RHS
    keep_indices = list(range(n)) + [n + m]  # original x columns + RHS
    tableau = [[row[j] for j in keep_indices] for row in tableau]
    # Rebuild Phase II objective: minimize sum(x) => c = [1]*n
    obj_phase2 = [1]*n + [0]

    # Compute reduced costs: obj := c - sum(c_B * row_i) where basic vars among original x have c_B=1
    # First, find basics again in the reduced tableau (only original x columns)
    basics_phase2 = basic_column_index(tableau, m, n)
    obj = obj_phase2[:]
    # Subtract rows for basic variables with cost 1
    for r, j in basics_phase2.items():
        c_B = 1.0
        for k in range(n + 1):
            obj[k] -= c_B * tableau[r][k]
    tableau[-1] = obj

    # Phase II
    simplex_minimize(tableau, n)

    # Extract solution x
    x = [0.0] * n
    basics = basic_column_index(tableau, m, n)
    for r, j in basics.items():
        x[j] = tableau[r][-1]

    # Objective value = sum(x)
    value = tableau[-1][-1]

    return x, value


# Example
if __name__ == "__main__":
    A = [[1, 2],
         [2, 1]]
    B = [4, 3]
    x_opt, val = two_phase_simplex(A, B)
    print("Optimal x:", x_opt)
    print("Optimal value (sum x):", val)
