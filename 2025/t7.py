# Simplex Method with Artificial Variables (Two-Phase)
# No external libraries used

def simplex(A, B, n, m):
    """
    Solve: minimize sum(x) subject to A x = B, x >= 0
    A: list of lists (m x n) constraint matrix
    B: list (m) RHS vector
    n: number of variables
    m: number of constraints
    """

    # Phase I: Add artificial variables
    # Objective: minimize sum of artificial variables
    tableau = []
    for i in range(m):
        row = A[i][:] + [0]*m + [B[i]]
        row[n+i] = 1  # artificial variable
        tableau.append(row)

    # Objective row for Phase I
    obj_row = [0]*(n+m) + [0]
    for i in range(m):
        obj_row[n+i] = -1
    tableau.append(obj_row)

    # Simplex iteration function
    def pivot(tableau, row, col):
        pivot_val = tableau[row][col]
        tableau[row] = [v/pivot_val for v in tableau[row]]
        for r in range(len(tableau)):
            if r != row:
                factor = tableau[r][col]
                tableau[r] = [tableau[r][c] - factor*tableau[row][c] for c in range(len(tableau[r]))]

    def simplex_iter(tableau):
        while True:
            # Find entering variable (most negative coefficient in objective row)
            obj = tableau[-1]
            col = min(range(len(obj)-1), key=lambda j: obj[j])
            if obj[col] >= 0:
                break  # optimal
            # Find leaving variable (minimum ratio test)
            ratios = []
            for i in range(len(tableau)-1):
                if tableau[i][col] > 0:
                    ratios.append((tableau[i][-1]/tableau[i][col], i))
            if not ratios:
                raise Exception("Unbounded")
            _, row = min(ratios)
            pivot(tableau, row, col)

    # Run Phase I
    simplex_iter(tableau)

    # Check feasibility
    if any(abs(tableau[-1][j]) > 1e-9 for j in range(n, n+m)):
        raise Exception("No feasible solution")

    # Remove artificial variables and set up Phase II
    tableau = [row[:n] + [row[-1]] for row in tableau[:-1]]
    obj_row = [1]*n + [0]  # minimize sum(x)
    tableau.append(obj_row)

    # Run Phase II
    simplex_iter(tableau)

    # Extract solution
    solution = [0]*n
    for j in range(n):
        col_vals = [tableau[i][j] for i in range(len(tableau)-1)]
        if col_vals.count(0) == len(col_vals)-1 and col_vals.count(1) == 1:
            row = col_vals.index(1)
            solution[j] = tableau[row][-1]

    return solution, tableau[-1][-1]


# Example usage
A = [[1, 2],
     [2, 1]]
B = [4, 3]
n, m = 2, 2

sol, val = simplex(A, B, n, m)
print("Optimal solution:", sol)
print("Optimal value:", val)