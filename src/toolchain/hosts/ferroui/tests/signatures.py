"""Compare Osprey's emitted C calls with Clang's lowering of the pinned ferroui.h."""
import re
import subprocess


def abi_type(spelling):
    # The Osprey text backend still spells pointer pointees; modern Clang emits opaque pointers.
    word = spelling.split()[0]
    return "ptr" if word.endswith("*") else word


def declarations(ir):
    result = {}
    for returns, name, arguments in re.findall(
            r"^declare ([^\n@]+)@(ferro_\w+)\(([^)]*)\)", ir, re.M):
        params = tuple(abi_type(a) for a in arguments.split(", ") if a)
        result[name] = (abi_type(returns.split()[-1]), params)
    return result


def check_signatures(ir, check_callbacks=True):
    observed = declarations(ir)
    source = '#include "ferroui.h"\n'
    for name in sorted(observed):
        source += f"__typeof__(&{name}) check_{name} = &{name};\n"
    # Obtain the actual callback ABI from the two callback typedefs too. A declaration of
    # ferro_app_run or ferro_frame_dispatcher alone erases this information to a pointer.
    callbacks = {"ferro_app_run": ("FerroStartFn", "0"),
                 "ferro_frame_dispatcher": ("FerroEventFn", "0, 0, 0")}
    if check_callbacks:
        for name, (typedef, args) in callbacks.items():
            source += f"int64_t invoke_{name}({typedef} callback) {{ return callback({args}); }}\n"
    header_ir = subprocess.check_output(
        ["clang", "-std=c11", "-Werror", "-S", "-emit-llvm", "-x", "c", "-", "-o", "-"],
        input=source, text=True, timeout=30)
    expected = declarations(header_ir)
    if not expected or expected != observed:
        raise ValueError(f"FerroUI ABI mismatch: {expected.items() ^ observed.items()}")
    if not check_callbacks:
        print(f"Checked {len(observed)} compiled FerroUI declarations against ferroui.h.")
        return
    for name in callbacks:
        body = re.search(r"^define [^\n]*@invoke_" + name + r"\([^\n]*\{\n(.*?)^}",
                         header_ir, re.M | re.S).group(1)
        call = re.search(r"\bcall (\w+) %\w+\(([^)]*)\)", body)
        signature = (call[1], tuple(abi_type(a) for a in call[2].split(", ")))
        sites = 0
        for function in re.findall(r"^define [^\n]*\{\n(.*?)^}", ir, re.M | re.S):
            calls = re.findall(r"= call i32 @" + name + r"\(([^)]*)\)", function)
            if not calls:
                continue
            casts = dict(re.findall(
                r"(%\w+) = bitcast (\w+ \([^)]*\))\* @\S+ to i8\*", function))
            for args in calls:
                operand = args.split(", ")[1 if name == "ferro_app_run" else 0].split()[-1]
                ret, params = casts[operand].removesuffix(")").split(" (")
                if (ret, tuple(params.split(", "))) != signature:
                    raise ValueError(f"{name}: {casts[operand]} differs from C callback {signature}")
                sites += 1
        if not sites:
            raise ValueError(f"No compiled call to {name}")
    print(f"Checked {len(observed)} compiled FerroUI declarations and both callback signatures.")
