class SimplexSolver:
    def __init__(self, A, b):
        """
        Solve: minimize sum(x) subject to A x = b, x >= 0
        A: list of lists
        b: list
        """
        self.A = [row[:] for row in A]
        self.b = b[:]
        self.m = len(A)
        self.n = len(A[0])

        # Objective: minimize sum(x)
        self.c = [1.0] * self.n

        # Build Phase I tableau
        self.build_phase1()

    # ---------------------------------------------------------
    # Utility: create zero matrix
    # ---------------------------------------------------------
    def zeros(self, r, c):
        return [[0.0 for _ in range(c)] for _ in range(r)]

    # ---------------------------------------------------------
    # Phase I tableau construction
    # ---------------------------------------------------------
    def build_phase1(self):
        m, n = self.m, self.n

        # artificial variables start at index n
        self.artificial_start = n
        total_vars = n + m

        # tableau: m+1 rows, total_vars+1 columns
        self.T = self.zeros(m + 1, total_vars + 1)

        # Fill constraints
        for i in range(m):
            for j in range(n):
                self.T[i][j] = self.A[i][j]
            self.T[i][n + i] = 1.0  # artificial variable
            self.T[i][-1] = self.b[i]

        # Phase I objective: minimize sum(artificial)
        for j in range(n, n + m):
            self.T[m][j] = 1.0

        # Initial basis = artificial vars
        self.basis = [n + i for i in range(m)]

        # Make objective row consistent
        for i in range(m):
            for j in range(total_vars + 1):
                self.T[m][j] -= self.T[i][j]

    # ---------------------------------------------------------
    # Pivot operation
    # ---------------------------------------------------------
    def pivot(self, row, col):
        pivot_val = self.T[row][col]

        # Normalize pivot row
        for j in range(len(self.T[row])):
            self.T[row][j] /= pivot_val

        # Eliminate column from other rows
        for i in range(len(self.T)):
            if i != row:
                factor = self.T[i][col]
                for j in range(len(self.T[i])):
                    self.T[i][j] -= factor * self.T[row][j]

    # ---------------------------------------------------------
    # Run simplex on current tableau
    # ---------------------------------------------------------
    def run_simplex(self):
        m = len(self.T)
        n = len(self.T[0])

        while True:
            # entering variable = most negative reduced cost
            col = min(range(n - 1), key=lambda j: self.T[m - 1][j])
            if self.T[m - 1][col] >= 0:
                break  # optimal

            # ratio test
            ratios = []
            for i in range(m - 1):
                if self.T[i][col] > 0:
                    ratios.append(self.T[i][-1] / self.T[i][col])
                else:
                    ratios.append(float('inf'))

            row = min(range(m - 1), key=lambda i: ratios[i])
            if ratios[row] == float('inf'):
                raise ValueError("Unbounded LP")

            # update basis
            self.basis[row] = col
            self.pivot(row, col)

    # ---------------------------------------------------------
    # Solve full problem
    # ---------------------------------------------------------
    def solve(self):
        # Phase I
        self.run_simplex()

        # Check feasibility
        if abs(self.T[-1][-1]) > 1e-9:
            raise ValueError("Infeasible system Ax=b")

        # Remove artificial columns
        n = self.n
        m = self.m
        new_T = self.zeros(m + 1, n + 1)

        # Copy constraint rows
        for i in range(m):
            for j in range(n):
                new_T[i][j] = self.T[i][j]
            new_T[i][-1] = self.T[i][-1]

        # Build Phase II objective row
        for j in range(n):
            new_T[m][j] = self.c[j]

        # Subtract c_b * row_b
        for i, bv in enumerate(self.basis):
            if bv < n:
                cb = self.c[bv]
                for j in range(n + 1):
                    new_T[m][j] -= cb * new_T[i][j]

        self.T = new_T

        # Phase II
        self.run_simplex()

        # Extract solution
        x = [0.0] * n
        for i, bv in enumerate(self.basis):
            if bv < n:
                x[bv] = self.T[i][-1]

        return x, self.T[-1][-1]


# ---------------------------------------------------------
# Example usage
# ---------------------------------------------------------
if __name__ == "__main__":
    A = [
        [1, 2, 1],
        [2, 0, 1]
    ]
    b = [4, 3]

    solver = SimplexSolver(A, b)
    x, obj = solver.solve()

    print("Optimal x =", x)
    print("Minimum sum(x) =", obj)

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

    
    solver = SimplexSolver(A, b)
    x, obj = solver.solve()

    print("Optimal x =", x)
    print("Minimum sum(x) =", obj)

    A = [
        [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0], # 0
        [1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0], # 1
        [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0], # 2
        [1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0], # 3
        [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0], # 4
        [0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0], # 5
        [1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0], # 6
        [1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0], # 7
        [1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0], # 8
        [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0]  # 9
    ]
    b = [43,89,31,61,63,59,44,42,68,67]

    solver = SimplexSolver(A, b)
    x, obj = solver.solve()

    print("Optimal x =", x)
    print("Minimum sum(x) =", obj)