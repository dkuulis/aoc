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

def simplex_phase(tableau, basis):
    n = len(tableau[0])-1
    m = len(tableau)-1

def simplex(A, B):
    """
    Solve: minimize sum(x) subject to A x = B, x >= 0
    A: list of lists (m x n) constraint matrix
    B: list (m) RHS vector

    Returns: optimal_value, solution_vector
    """

    m = len(A) # constraints
    n = len(A[0]) # variables

    # Build initial tableau with slack variables and maximum
    # tableau = constraints + slack + RHS
    tableau = [A[i] + [1 * (i == j) for j in range(m)] + [B[i]] for i in range(m)]
    tableau.append([-sum(A[i][j] for i in range(m)) for j in range(n)] + [0]*m + [-sum(B[i] for i in range(m))])
    basis = list(range(n, n+m))

    # phase I
    while True:

        # Step 1: Find entering variable (most negative in objective row)
        col = min(range(n+m), key=lambda i: tableau[-1][i])
        if tableau[-1][col] >= 0:
            break # optimal reached

        # Step 2: Find leaving variable (minimum ratio test)
        ratios = [div(tableau[i][-1], tableau[i][col]) for i in range(m)] # TODO div
        row = min(range(m), key=lambda i: ratios[i])
        if ratios[row] == float('inf'):
            raise Exception("Unbounded problem")

        # Step 3: Pivot
        pivot(tableau, basis, row, col)

    # check feasibility
    if any(b >= n for b in basis): # artificial variable still in basis
        raise Exception("Infeasible")

    # phase II alreayd optimal there are no non-basic variables

    # Extract solution
    solution = [0]*n
    for i in range(m):
        if basis[i] < n: # only original variables, not slack
            solution[basis[i]] = tableau[i][-1]
    optimal_value = tableau[-1][-1]

    return optimal_value, solution

A = [
    [1, 2],
    [2, 1]
    ]
B = [4, 3]

opt_val, sol = simplex(A, B)
print("Optimal value:", opt_val)
print("Solution:", sol)

A = [
    [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0],
    [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0],
    [0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0]
]
b = [53.0, 32.0, 23.0, 39.0, 23.0, 30.0, 20.0, 39.0, 44.0, 50.0]

opt_val, sol = simplex(A, b)
print("Optimal value:", opt_val)
print("Solution:", sol)