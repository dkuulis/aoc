def solve_rectangular(A, B):
    """
    Solve Ax = B for rectangular A (m x n).
    Uses Gaussian elimination with partial pivoting.
    
    Returns:
        - unique solution: list of length n
        - "infinite": infinite solutions
        - None: no solution
    """

    # Deep copy
    A = [row[:] for row in A]
    B = B[:]

    m = len(A)
    n = len(A[0])

    row = 0  # current row for pivot

    pivot_cols = []  # track pivot column indices

    # Forward elimination
    for col in range(n):
        # Find pivot row
        pivot = max(range(row, m), key=lambda r: abs(A[r][col]))
        if abs(A[pivot][col]) < 1e-12:
            continue  # no pivot in this column

        # Swap rows
        A[row], A[pivot] = A[pivot], A[row]
        B[row], B[pivot] = B[pivot], B[row]

        pivot_cols.append(col)

        # Eliminate below
        for r in range(row + 1, m):
            factor = A[r][col] / A[row][col]
            for c in range(col, n):
                A[r][c] -= factor * A[row][c]
            B[r] -= factor * B[row]

        row += 1
        if row == m:
            break

    # Compute ranks
    rankA = 0
    rankAug = 0

    for i in range(m):
        rowA_zero = all(abs(x) < 1e-12 for x in A[i])
        rowAug_zero = rowA_zero and abs(B[i]) < 1e-12

        if not rowA_zero:
            rankA += 1
        if not rowAug_zero:
            rankAug += 1

    # No solution
    if rankA < rankAug:
        return None

    # Infinite solutions
    if rankA < n:
        return "infinite"

    # Unique solution: back substitution
    x = [0] * n

    # Work backwards through pivot rows
    for i in reversed(range(rankA)):
        col = pivot_cols[i]
        s = sum(A[i][j] * x[j] for j in range(col + 1, n))
        x[col] = (B[i] - s) / A[i][col]

    return x

# overdet
A = [
    [1, 1],
    [2, 2],
    [3, 3]
]
B = [2, 4, 6]
print(solve_rectangular(A, B))

#inconsistent
A = [
    [1, 1],
    [2, 2],
    [3, 3]
]
B = [2, 4, 7]
print(solve_rectangular(A, B))

#solved
A = [
    [1, 2],
    [3, 4],
    [5, 6]
]
B = [5, 11, 17]

print(solve_rectangular(A, B))

# simple
A = [
    [2, 1, -1],
    [-3, -1, 2],
    [-2, 1, 2]
]
B = [8, -11, -3]
print(solve_rectangular(A, B))

# infin
A = [[1, 1], [2, 2]]
B = [3, 6]
print(solve_rectangular(A, B))

A = [
    [1e-10, 1],
    [1,     1]
]
B = [1, 2]
print(solve_rectangular(A, B))

