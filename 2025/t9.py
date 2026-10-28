# Two-Phase Simplex Method with Explicit Basis Tracking
# Minimizes sum(x) subject to A x = B, x >= 0

def two_phase_simplex(A, B):
    """
    Solve: minimize sum(x) subject to A x = B, x >= 0
    A: list of lists (m x n) constraint matrix
    B: list (m) RHS vector
    m = len(A)
    """

    n = len(A[0])

    # Build Phase I tableau: [A | I_art | B]
    tableau = []
    basis = []  # track which variable is basic in each row
    for i in range(m):
        row = A[i][:] + [0]*m + [B[i]]
        row[n+i] = 1  # artificial variable
        tableau.append(row)
        basis.append(n+i)  # artificial variable initially basic

    # Objective row for Phase I
    obj = [0]*(n+m) + [0]
    for i in range(m):
        obj[n+i] = 1
    for i in range(m):
        for j in range(n+m+1):
            obj[j] -= tableau[i][j]
    tableau.append(obj)

    def pivot(tableau, basis, pr, pc):
        piv = tableau[pr][pc]
        tableau[pr] = [v / piv for v in tableau[pr]]
        for r in range(len(tableau)):
            if r != pr:
                factor = tableau[r][pc]
                if factor != 0:
                    tableau[r] = [tableau[r][c] - factor * tableau[pr][c] for c in range(len(tableau[r]))]
        basis[pr] = pc  # update basis

    def choose_entering(obj_row, num_cols_no_rhs):
        entering = None
        min_val = 0
        for j in range(num_cols_no_rhs):
            if obj_row[j] < min_val - 1e-12:
                min_val = obj_row[j]
                entering = j
        return entering

    def choose_leaving(tableau, entering_col):
        best = None
        best_ratio = None
        for i in range(len(tableau)-1):
            a = tableau[i][entering_col]
            if a > 1e-12:
                ratio = tableau[i][-1] / a
                if ratio < -1e-12:
                    continue
                if best is None or ratio < best_ratio - 1e-12:
                    best = i
                    best_ratio = ratio
        return best

    def simplex_minimize(tableau, basis, num_cols_no_rhs, phase):
        step = 0
        while True:
            obj_row = tableau[-1]
            col = choose_entering(obj_row, num_cols_no_rhs)
            if col is None:
                break
            row = choose_leaving(tableau, col)
            if row is None:
                raise Exception("Unbounded")
            pivot(tableau, basis, row, col)
            step += 1
            print(f"Phase {phase}, Pivot {step}: entering x{col}, leaving row {row}")
            print("Basis:", basis)
            print("Tableau:")
            for r in tableau:
                print(["{:.2f}".format(v) for v in r])
            print()

    # Phase I
    simplex_minimize(tableau, basis, n+m, phase=1)
    if tableau[-1][-1] > 1e-9:
        raise Exception("Infeasible")

    # Extract solution
    x = [0.0]*n
    for r, j in enumerate(basis):
        if j < n:
            x[j] = tableau[r][-1]
    value = tableau[-1][-1]
    return x, value


# Example
if __name__ == "__main__":
    A = [[1, 2],
         [2, 1]]
    B = [4, 3]
    x_opt, val = two_phase_simplex(A, B)
    print("Optimal x:", x_opt)
    print("Optimal value:", val)
