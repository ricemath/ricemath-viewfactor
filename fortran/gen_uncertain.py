"""Make the optional uncertain Fortran module and its test dispatch (imported by gen.py)."""

import re
from collections.abc import Callable
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROPAGATE = HERE.parent / "capi/include/ricemath_viewfactor_propagate.h"


def uncertain_functions(
    functions: Callable[[], list],
    base: Callable[[str], str],
) -> list:
    """Return the plain double functions that have a C _propagate function, in header order."""
    wanted = set(re.findall(r"rm_viewfactor_(\w+)_propagate\(", PROPAGATE.read_text("utf-8")))
    found = [(n, a) for n, a in functions() if not n.endswith("_f32") and base(n) in wanted]
    assert len(found) == len(wanted), "a propagate function has no plain function"
    return found


def real_args(args: list) -> list:
    """Return (kind, name) for the inputs of a plain function: real, rect or count."""
    out = []
    for ctype, _, arg in args:
        if arg == "out":
            continue
        kind = "rect" if "rect" in ctype else "count" if ctype == "uint32_t" else "real"
        out.append((kind, arg))
    return out


def flat_count(items: list) -> int:
    """Return the number of measured real inputs."""
    return sum(4 if kind == "rect" else kind == "real" for kind, _ in items)


def module(
    note: str,
    functions: Callable[[], list],
    base: Callable[[str], str],
    text: Callable[[list], str],
) -> str:
    """Return the Fortran module with the measured type and the generic interfaces."""
    template = (HERE / "uncertain.f90.in").read_text(encoding="utf-8")
    ifaces, generics, procs, privates, renames = [], [], [], [], []
    for name, args in uncertain_functions(functions, base):
        short = base(name)
        items = real_args(args)
        n = flat_count(items)
        count = [a for k, a in items if k == "count"]
        cdecl = ["value, std_dev, corr", *count, "ov, os, note, grad, detail"]
        ifaces += [
            f"    function c_{short}({', '.join(cdecl)}) &",
            f"        bind(c, name='{name}_propagate') result(code)",
            "      import",
            "      real(c_double), intent(in) :: value(*), std_dev(*)",
            "      type(c_ptr), value :: corr"]
        ifaces += [f"      integer(c_int32_t), value, intent(in) :: {a}" for a in count]
        ifaces += ["      real(c_double), intent(inout) :: ov, os, grad(*)",
                   "      integer(c_int32_t), intent(inout) :: note",
                   "      type(rm_viewfactor_error_detail), intent(inout), optional :: detail",
                   "      integer(c_int32_t) :: code", f"    end function c_{short}", ""]
        sig = ", ".join([*[a for _, a in items], "out", "detail", "corr"])
        reals = [a for k, a in items if k == "real"]
        rects = [a for k, a in items if k == "rect"]
        flat_v, flat_s = [], []
        for kind, a in items:
            if kind == "real":
                flat_v.append(f"{a}%value")
                flat_s.append(f"{a}%std_dev")
            elif kind == "rect":
                for f in ("x0", "x1", "y0", "y1"):
                    flat_v.append(f"{a}%{f}%value")
                    flat_s.append(f"{a}%{f}%std_dev")
        call = ", ".join(["uv_", "us_", "ucp_", *count, "utmp_%value, utmp_%std_dev, utmp_%note",
                          "utmp_%gradient", "detail"])
        procs.append(f"  function {short}_u({sig}) result(code)")
        if reals:
            procs.append(f"    type(measured), intent(in) :: {', '.join(reals)}")
        if rects:
            procs.append(f"    type(measured_rect), intent(in) :: {', '.join(rects)}")
        procs += [f"    integer(c_int32_t), intent(in) :: {a}" for a in count]
        procs += [
            "    type(measured_out), intent(inout) :: out",
            "    type(rm_viewfactor_error_detail), intent(inout), optional :: detail",
            "    real(c_double), intent(in), optional :: corr(:, :)",
            "    integer(c_int32_t) :: code",
            "    type(measured_out) :: utmp_",
            f"    real(c_double) :: uv_({n}), us_({n})",
            f"    real(c_double), target :: uflat_({n * n})", "    type(c_ptr) :: ucp_",
            f"    uv_ = [{', '.join(flat_v)}]", f"    us_ = [{', '.join(flat_s)}]",
            f"    allocate (utmp_%gradient({n}))",
            f"    code = corr_pointer({n}, uflat_, ucp_, corr, detail)",
            "    if (code /= 0) return",
            f"    code = c_{short}({call})",
            "    if (code == 0) out = utmp_", f"  end function {short}_u", ""]
        privates += [f"{short}_u", f"c_{short}", f"plain_{short}"]
        renames.append(f"plain_{short} => {name}")
        generics += [f"  interface {name}", f"    procedure :: plain_{short}",
                     f"    module procedure {short}_u", f"  end interface {name}", ""]
    out = template.replace("@C_INTERFACES@\n", text(ifaces))
    out = out.replace("@USE@\n", text(["  use ricemath_viewfactor, " + ", ".join(renames)]))
    out = out.replace("@PRIVATE@\n", text(["  private :: " + ", ".join(privates)]))
    out = out.replace("@GENERICS@\n", "\n".join(generics) + "\n")
    out = out.replace("@PROCEDURES@\n", text(procs))
    return f"! {note}\n" + out


def dispatch(
    note: str,
    functions: Callable[[], list],
    base: Callable[[str], str],
    text: Callable[[list], str],
) -> str:
    """Return the include that calls one uncertain function by name from flat arrays."""
    lines = [f"! {note}",
             "subroutine call_u(name, v, s, c, shields, o, code, detail, known)",
             "  character(*), intent(in) :: name",
             "  real(c_double), intent(in) :: v(:), s(:)",
             "  real(c_double), intent(in), optional :: c(:, :)",
             "  integer(c_int32_t), intent(in) :: shields",
             "  type(measured_out), intent(inout) :: o",
             "  integer(c_int32_t), intent(out) :: code",
             "  type(rm_viewfactor_error_detail), intent(inout) :: detail",
             "  logical, intent(out) :: known",
             "  known = .true.", "  code = -1", "  select case (name)"]
    for name, args in uncertain_functions(functions, base):
        actual, pos = [], 1
        for kind, _ in real_args(args):
            if kind == "real":
                actual.append(f"measured(v({pos}), s({pos}))")
                pos += 1
            elif kind == "rect":
                actual.append("measured_rect(" + ", ".join(
                    f"measured(v({pos + i}), s({pos + i}))" for i in range(4)) + ")")
                pos += 4
            else:
                actual.append("shields")
        lines += [f"  case ('{base(name)}')",
                  f"    code = {name}({', '.join(actual)}, o, detail, c)"]
    lines += ["  case default", "    known = .false.", "  end select", "end subroutine call_u", ""]
    return text(lines)
