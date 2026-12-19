from math import sqrt, hypot

# Double-size flat Loft Shell:
# Outer bottom (y=0):  32 x 16 -> x in [-16, 16], z in [-8, 8]
# Outer top   (y=80):  60 x 30 -> x in [-30, 30], z in [-15, 15]
# Wall thickness t = 4, open top (y=80).

H = 80.0
t = 4.0
X0, X1 = 16.0, 30.0
Z0, Z1 = 8.0, 15.0
a = (X1 - X0) / H  # 14/80 = 7/40 = 0.175
b = (Z1 - Z0) / H  #  7/80 = 0.0875

sa = hypot(1.0, a)  # sqrt(1 + a^2)
sb = hypot(1.0, b)  # sqrt(1 + b^2)

# Method A: Closed-form polynomial integral of 4*(x0 + a*y)*(z0 + b*y)
def poly_vol(x0, z0, y1, y2):
    return 4.0 * (
        x0 * z0 * (y2 - y1)
        + 0.5 * (x0 * b + z0 * a) * (y2**2 - y1**2)
        + (a * b / 3.0) * (y2**3 - y1**3)
    )

V_outer = poly_vol(X0, Z0, 0.0, H)
x0_in = X0 - t * sa
z0_in = Z0 - t * sb
V_inner = poly_vol(x0_in, z0_in, t, H)
V_shell = V_outer - V_inner

# Method B: Face-by-face exact geometry (11 faces)
# Using origin = (0, 40, 0) (bbox midpoint of [-30,30]x[0,80]x[-15,15])
# For each face: exact area and exact integral of (z - 0) * n_z dA.
# Note: Only faces with n_z != 0 contribute to integral(z * n_z dA):
#   - Outer +Z and -Z walls
#   - Inner +Z and -Z walls
# Let's compute ALL 11 faces' exact areas and exact integral(z * n_z dA)!

def trap_area_and_znz(y1, y2, x0, z0, is_z_wall, outward_sign):
    # If is_z_wall: wall is z = s*(z0 + b*y) with s = +1 or -1; x runs in [-(x0+a*y), +(x0+a*y)].
    # Outward normal for outer +Z wall (outward_sign=+1): (0, -b, +1)/sb.
    # For inner +Z wall (outward_sign=-1, pointing into cavity toward -Z): (0, +b, -1)/sb.
    # For outer -Z wall (outward_sign=+1 on -z side): z = -(z0+b*y), n = (0, -b, -1)/sb -> z*n_z = +(z0+b*y)/sb (SAME as +Z!).
    # Element of area along y: dA = 2*(x0 + a*y) * sb * dy.
    # Integral of area:
    #   A = 2*sb * [ x0*(y2-y1) + 0.5*a*(y2^2 - y1^2) ]
    # Integral of z * n_z dA:
    #   z * n_z * dA = outward_sign * (z0 + b*y) * (1/sb) * 2*(x0 + a*y) * sb * dy
    #                = outward_sign * 2 * (x0 + a*y) * (z0 + b*y) * dy
    # Notice sb cancels! And 2 walls (+Z and -Z) together give 4 * integral (x0+a*y)(z0+b*y) dy = V!
    if is_z_wall:
        area = 2.0 * sb * (x0 * (y2 - y1) + 0.5 * a * (y2**2 - y1**2))
        znz = outward_sign * 2.0 * (
            x0 * z0 * (y2 - y1)
            + 0.5 * (x0 * b + z0 * a) * (y2**2 - y1**2)
            + (a * b / 3.0) * (y2**3 - y1**3)
        )
    else:
        # X wall: x = +-(x0 + a*y), z in [-(z0+b*y), +(z0+b*y)], n_z = 0!
        area = 2.0 * sa * (z0 * (y2 - y1) + 0.5 * b * (y2**2 - y1**2))
        znz = 0.0
    return area, znz

A_outer_bot = 4.0 * X0 * Z0
A_outer_x, V_outer_x = trap_area_and_znz(0.0, H, X0, Z0, False, +1.0)
A_outer_z, V_outer_z = trap_area_and_znz(0.0, H, X0, Z0, True, +1.0)

X_in_bot = x0_in + a * t
Z_in_bot = z0_in + b * t
X_in_top = x0_in + a * H
Z_in_top = z0_in + b * H

A_inner_bot = 4.0 * X_in_bot * Z_in_bot
A_inner_x, V_inner_x = trap_area_and_znz(t, H, x0_in, z0_in, False, -1.0)
A_inner_z, V_inner_z = trap_area_and_znz(t, H, x0_in, z0_in, True, -1.0)
A_rim = 4.0 * X1 * Z1 - 4.0 * X_in_top * Z_in_top

A_total = A_outer_bot + 2*A_outer_x + 2*A_outer_z + A_inner_bot + 2*A_inner_x + 2*A_inner_z + A_rim
V_div = 2*V_outer_z + 2*V_inner_z

print(f"a = {a}, sqrt(1+a^2) = {sa:.15f}")
print(f"b = {b}, sqrt(1+b^2) = {sb:.15f}")
print(f"Inner bottom half-dims (y=4):  X={X_in_bot:.15f}, Z={Z_in_bot:.15f}")
print(f"Inner top    half-dims (y=80): X={X_in_top:.15f}, Z={Z_in_top:.15f}")
print(f"V_outer = {V_outer:.15f}")
print(f"V_inner = {V_inner:.15f}")
print(f"V_shell (poly) = {V_shell:.15f}")
print(f"V_shell (div)  = {V_div:.15f}")
print(f"A_total        = {A_total:.15f}")
print()
print("Face breakdown (analytic):")
print(f"  outer bottom (1): area = {A_outer_bot:.15f}, vol_z = 0")
print(f"  outer X wall (x2): each area = {A_outer_x:.15f}, vol_z = {V_outer_x:.15f}")
print(f"  outer Z wall (x2): each area = {A_outer_z:.15f}, vol_z = {V_outer_z:.15f}")
print(f"  inner bottom (1): area = {A_inner_bot:.15f}, vol_z = 0")
print(f"  inner X wall (x2): each area = {A_inner_x:.15f}, vol_z = {V_inner_x:.15f}")
print(f"  inner Z wall (x2): each area = {A_inner_z:.15f}, vol_z = {V_inner_z:.15f}")
print(f"  top rim      (1): area = {A_rim:.15f}, vol_z = 0")
print()
print("Comparison with kernel reported in brief:")
k_vol = 40096.7561378112
k_area = 20765.723134724863
print(f"  kernel_vol - analytic_vol = {k_vol - V_shell:+.15e}")
print(f"  kernel_area - analytic_area = {k_area - A_total:+.15e}")
