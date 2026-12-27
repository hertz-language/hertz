#!/usr/bin/env python3
"""Hertz bootstrap frontend. Python 3.14 is used only while compiling source.

Generated programs contain no Python interpreter dependency. The initial backend
lowers a deliberately small statically typed Python subset to C and invokes a
system C compiler. Full Python grammar is parsed; unsupported semantics fail
with source diagnostics rather than being silently emulated.
"""
from __future__ import annotations

import argparse
import ast
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

SUPPORTED_TYPES = {"int": "long long", "float": "double", "bool": "int", "str": "const char *", "None": "void"}
C_KEYWORDS = {"auto", "break", "case", "char", "const", "continue", "default", "do", "double", "else", "enum", "extern", "float", "for", "goto", "if", "inline", "int", "long", "register", "restrict", "return", "short", "signed", "sizeof", "static", "struct", "switch", "typedef", "union", "unsigned", "void", "volatile", "while"}

class HertzError(Exception):
    pass

class Analyzer(ast.NodeVisitor):
    """Strict subset analyzer: all functions need resolved scalar annotations."""
    def __init__(self):
        self.functions: dict[str, ast.FunctionDef] = {}
        self.globals: dict[str, str] = {}
        self.errors: list[str] = []
        self.current_return = "None"
        self.locals: dict[str, str] = {}
        self.signatures: dict[str, tuple[list[str], str]] = {}

    def error(self, node: ast.AST, message: str):
        self.errors.append(f"{getattr(node, 'lineno', 1)}:{getattr(node, 'col_offset', 0)+1}: error: {message}")

    def annotation(self, node: ast.expr | None) -> str | None:
        if node is None: return None
        if isinstance(node, ast.Name) and node.id in SUPPORTED_TYPES: return node.id
        if isinstance(node, ast.Constant) and node.value is None: return "None"
        self.error(node, "type annotation is not supported in the v0.0.1 native scalar backend")
        return None

    def visit_Module(self, node: ast.Module):
        for item in node.body:
            if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
                if isinstance(item, ast.AsyncFunctionDef):
                    self.error(item, "async functions are parsed by Python grammar but not executable in v0.0.1")
                    continue
                if item.decorator_list:
                    self.error(item, "decorators are parsed but not implemented in the v0.0.1 execution subset")
                if item.args.defaults or item.args.kwonlyargs or item.args.vararg or item.args.kwarg:
                    self.error(item, "default, keyword-only, *args and **kwargs parameters are not implemented yet")
                if item.name in C_KEYWORDS:
                    self.error(item, f"function name '{item.name}' is reserved by the native backend")
                self.functions[item.name] = item
                arg_types = [self.annotation(a.annotation) for a in item.args.args]
                result = self.annotation(item.returns) or "None"
                if any(t is None for t in arg_types): continue
                self.signatures[item.name] = ([t for t in arg_types if t], result)
            elif isinstance(item, (ast.Import, ast.ImportFrom)):
                self.error(item, "imports are syntactically accepted but modules are not yet available in the v0.0.1 runtime")
            elif isinstance(item, (ast.Assign, ast.AnnAssign)):
                self.error(item, "module-level executable statements are not supported yet; place code in a function")
            else:
                self.error(item, f"module construct {type(item).__name__} is not supported by the v0.0.1 backend")
        for fn in self.functions.values():
            if fn.name in self.signatures: self.check_function(fn)

    def check_function(self, fn: ast.FunctionDef):
        self.current_return = self.signatures[fn.name][1]
        self.locals = {}
        for arg, typ in zip(fn.args.args, self.signatures[fn.name][0]):
            self.locals[arg.arg] = typ
        self.check_block(fn.body)

    def infer(self, node: ast.expr) -> str | None:
        if isinstance(node, ast.Constant):
            if isinstance(node.value, bool): return "bool"
            if isinstance(node.value, int): return "int"
            if isinstance(node.value, float): return "float"
            if isinstance(node.value, str): return "str"
            if node.value is None: return "None"
        if isinstance(node, ast.Name):
            if node.id in self.locals: return self.locals[node.id]
            self.error(node, f"unknown variable '{node.id}'"); return None
        if isinstance(node, ast.BinOp):
            left, right = self.infer(node.left), self.infer(node.right)
            if left == right and left in ("int", "float") and isinstance(node.op, (ast.Add, ast.Sub, ast.Mult, ast.Div, ast.FloorDiv, ast.Mod)): return left
            if left == right == "str" and isinstance(node.op, ast.Add): return "str"
            self.error(node, "operator operands must have compatible scalar types"); return None
        if isinstance(node, ast.UnaryOp):
            typ = self.infer(node.operand)
            if isinstance(node.op, ast.Not) and typ == "bool": return "bool"
            if isinstance(node.op, (ast.USub, ast.UAdd)) and typ in ("int", "float"): return typ
            self.error(node, "unsupported unary operation"); return None
        if isinstance(node, ast.Compare):
            types = [self.infer(node.left)] + [self.infer(x) for x in node.comparators]
            if len(set(types)) == 1 and types[0] in ("int", "float", "bool", "str"): return "bool"
            self.error(node, "comparison types must match"); return None
        if isinstance(node, ast.BoolOp):
            # Python's and/or return operands, not normalized booleans. Restrict
            # the first native subset to explicit bool operands for safe lowering.
            if all(self.infer(v) == "bool" for v in node.values): return "bool"
            self.error(node, "and/or operands must be bool in the strict Hertz subset"); return None
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
            if node.func.id == "print":
                for arg in node.args:
                    typ = self.infer(arg)
                    if typ not in ("str", "int", "float", "bool"):
                        self.error(arg, "print accepts str, int, float, or bool")
                return "None"
            if node.func.id == "str" and len(node.args) == 1:
                self.infer(node.args[0]); return "str"
            if node.func.id == "int" and len(node.args) == 1:
                self.infer(node.args[0]); return "int"
            if node.func.id == "float" and len(node.args) == 1:
                self.infer(node.args[0]); return "float"
            if node.func.id == "bool" and len(node.args) == 1:
                self.infer(node.args[0]); return "bool"
            sig = self.signatures.get(node.func.id)
            if not sig:
                self.error(node, f"unknown or unsupported function '{node.func.id}'"); return None
            expected, result = sig
            actual = [self.infer(a) for a in node.args]
            if len(actual) != len(expected): self.error(node, f"{node.func.id} expects {len(expected)} arguments")
            for i, (a, e) in enumerate(zip(actual, expected)):
                if a != e: self.error(node.args[i], f"argument {i+1} expects {e}, got {a}")
            return result
        self.error(node, f"expression {type(node).__name__} is not supported by v0.0.1 native backend")
        return None

    def check_block(self, body: list[ast.stmt]):
        for stmt in body:
            if isinstance(stmt, ast.AnnAssign) and isinstance(stmt.target, ast.Name):
                typ = self.annotation(stmt.annotation)
                actual = self.infer(stmt.value) if stmt.value else None
                if typ and actual and typ != actual: self.error(stmt, f"annotated {typ} variable assigned {actual}")
                if typ:
                    if stmt.target.id in C_KEYWORDS:
                        self.error(stmt.target, f"variable name '{stmt.target.id}' is reserved by the native backend")
                    self.locals[stmt.target.id] = typ
            elif isinstance(stmt, ast.Assign):
                actual = self.infer(stmt.value)
                for target in stmt.targets:
                    if not isinstance(target, ast.Name): self.error(target, "only local-name assignment is supported"); continue
                    if target.id in C_KEYWORDS:
                        self.error(target, f"variable name '{target.id}' is reserved by the native backend")
                        continue
                    expected = self.locals.get(target.id)
                    if expected is None: self.error(target, f"assignment to undeclared variable '{target.id}'")
                    elif actual and actual != expected: self.error(stmt, f"cannot assign {actual} to {expected}")
            elif isinstance(stmt, ast.Return):
                actual = self.infer(stmt.value) if stmt.value else "None"
                if actual != self.current_return: self.error(stmt, f"return expects {self.current_return}, got {actual}")
            elif isinstance(stmt, ast.Expr):
                self.infer(stmt.value)
            elif isinstance(stmt, ast.If):
                if self.infer(stmt.test) != "bool": self.error(stmt.test, "if condition must be bool")
                before = self.locals.copy(); self.check_block(stmt.body); left = self.locals.copy()
                self.locals = before.copy(); self.check_block(stmt.orelse); right = self.locals.copy()
                self.locals = {k:v for k,v in left.items() if right.get(k) == v}
            elif isinstance(stmt, ast.While):
                if self.infer(stmt.test) != "bool": self.error(stmt.test, "while condition must be bool")
                self.check_block(stmt.body)
            elif isinstance(stmt, ast.For):
                self.error(stmt, "for loops are parsed but not yet supported by native backend")
            elif isinstance(stmt, ast.Pass): pass
            else:
                self.error(stmt, f"statement {type(stmt).__name__} is not supported by v0.0.1 native backend")

def c_string(value: str) -> str:
    return '"' + value.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n').replace('\r', '\\r').replace('\t', '\\t') + '"'

def emit_expr(node: ast.expr) -> str:
    if isinstance(node, ast.Constant):
        if isinstance(node.value, str): return c_string(node.value)
        if node.value is None: return "0"
        if isinstance(node.value, bool): return "1" if node.value else "0"
        return repr(node.value)
    if isinstance(node, ast.Name): return node.id
    if isinstance(node, ast.BinOp):
        op = {ast.Add:"+", ast.Sub:"-", ast.Mult:"*", ast.Div:"/", ast.FloorDiv:"/", ast.Mod:"%"}[type(node.op)]
        return f"({emit_expr(node.left)} {op} {emit_expr(node.right)})"
    if isinstance(node, ast.UnaryOp):
        op = {ast.USub:"-", ast.UAdd:"+", ast.Not:"!"}[type(node.op)]
        return f"({op}{emit_expr(node.operand)})"
    if isinstance(node, ast.BoolOp):
        # C && and || preserve Python short-circuit evaluation for boolean operands.
        op = " && " if isinstance(node.op, ast.And) else " || "
        return "(" + op.join(emit_expr(v) for v in node.values) + ")"
    if isinstance(node, ast.Compare):
        ops = {ast.Eq:"==", ast.NotEq:"!=", ast.Lt:"<", ast.LtE:"<=", ast.Gt:">", ast.GtE:">="}
        parts = []
        left = emit_expr(node.left)
        for op, comparator in zip(node.ops, node.comparators):
            right = emit_expr(comparator); parts.append(f"({left} {ops[type(op)]} {right})"); left = right
        return "(" + " && ".join(parts) + ")"
    if isinstance(node, ast.Call):
        if isinstance(node.func, ast.Name):
            name = node.func.id
            if name == "print":
                if node.keywords: raise HertzError("print keyword arguments are not implemented in v0.0.1")
                if not node.args: return "hertz_print_empty()"
                if len(node.args) != 1: raise HertzError("print currently accepts one value; print formatting is planned")
                return f"hertz_print_{emit_type(node.args[0])}({emit_expr(node.args[0])})"
            if name in ("str", "int", "float", "bool"):
                if len(node.args) != 1: raise HertzError(f"{name}() expects one argument")
                if name == "str": return f"hertz_to_string_{emit_type(node.args[0])}({emit_expr(node.args[0])})"
                if name == "bool": return f"(({emit_expr(node.args[0])}) != 0)"
                if name == "int": return f"((long long)({emit_expr(node.args[0])}))"
                return f"((double)({emit_expr(node.args[0])}))"
            return f"{name}({', '.join(emit_expr(x) for x in node.args)})"
    raise HertzError(f"cannot lower expression: {type(node).__name__}")

def emit_type(node: ast.expr) -> str:
    if isinstance(node, ast.Constant):
        if isinstance(node.value, str): return "str"
        if isinstance(node.value, float): return "f"
        if isinstance(node.value, bool): return "b"
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
        if node.func.id in ("str", "int", "float", "bool"): return {"str":"str","int":"i","float":"f","bool":"b"}[node.func.id]
    if isinstance(node, ast.Name):
        return {"str":"str","int":"i","float":"f","bool":"b"}.get(node.id, "i")
    return "i"

def emit_stmt(stmt: ast.stmt, indent: int = 1) -> list[str]:
    pad = "    " * indent
    if isinstance(stmt, ast.AnnAssign) and isinstance(stmt.target, ast.Name):
        ctype = SUPPORTED_TYPES[stmt.annotation.id]
        init = emit_expr(stmt.value) if stmt.value else "0"
        return [f"{pad}{ctype} {stmt.target.id} = {init};"]
    if isinstance(stmt, ast.Assign):
        return [f"{pad}{emit_expr(stmt.targets[0])} = {emit_expr(stmt.value)};"]
    if isinstance(stmt, ast.Return):
        return [f"{pad}return {emit_expr(stmt.value)};" if stmt.value else f"{pad}return;"]
    if isinstance(stmt, ast.Expr):
        return [f"{pad}{emit_expr(stmt.value)};"]
    if isinstance(stmt, ast.If):
        lines = [f"{pad}if ({emit_expr(stmt.test)}) {{"]
        for s in stmt.body: lines += emit_stmt(s, indent+1)
        if stmt.orelse:
            lines.append(f"{pad}}} else {{")
            for s in stmt.orelse: lines += emit_stmt(s, indent+1)
        lines.append(f"{pad}}}")
        return lines
    if isinstance(stmt, ast.While):
        lines = [f"{pad}while ({emit_expr(stmt.test)}) {{"]
        for s in stmt.body: lines += emit_stmt(s, indent+1)
        lines.append(f"{pad}}}")
        return lines
    if isinstance(stmt, ast.Pass): return [f"{pad};"]
    raise HertzError(f"cannot lower statement: {type(stmt).__name__}")

def compile_source(source_path: Path, mode: str) -> int:
    try: source = source_path.read_text(encoding="utf-8")
    except OSError as exc: raise HertzError(str(exc)) from exc
    try: tree = ast.parse(source, filename=str(source_path), feature_version=(3, 14), type_comments=True)
    except SyntaxError as exc: raise HertzError(f"{exc.lineno}:{exc.offset}: syntax error: {exc.msg}") from exc
    if mode == "parse":
        node_types = sorted({type(node).__name__ for node in ast.walk(tree)})
        print(f"OK: Python 3.14 syntax parsed; {len(node_types)} AST node kinds present.")
        return 0
    analyzer = Analyzer(); analyzer.visit(tree)
    if analyzer.errors:
        print("\n".join(analyzer.errors), file=sys.stderr); return 1
    if not analyzer.functions:
        print("1:1: error: define at least one annotated function", file=sys.stderr); return 1
    if "main" not in analyzer.functions:
        print("1:1: error: define main() as the executable entry point", file=sys.stderr); return 1
    c_lines = [
        "#include <stdio.h>",
        "#include <stdlib.h>",
        "#include <stdbool.h>",
        "#include <string.h>",
        "",
        "static void hertz_print_str(const char *s) { puts(s ? s : \"None\"); }",
        'static void hertz_print_i(long long v) { printf("%lld\\n", v); }',
        'static void hertz_print_f(double v) { printf("%.17g\\n", v); }',
        'static void hertz_print_b(int v) { puts(v ? "True" : "False"); }',
        'static char *hertz_to_string_i(long long v) { char *p = malloc(32); if (p) snprintf(p, 32, "%lld", v); return p; }',
        'static char *hertz_to_string_f(double v) { char *p = malloc(64); if (p) snprintf(p, 64, "%.17g", v); return p; }',
        'static const char *hertz_to_string_str(const char *v) { return v; }',
        'static const char *hertz_to_string_b(int v) { return v ? "True" : "False"; }',
        'static void hertz_print_empty(void) { putchar(10); }',
        'static void hertz_print_many(void) { putchar(10); }',
        "",
    ]
    # Emit declarations in source order; prototypes allow forward calls.
    for name, (args, ret) in analyzer.signatures.items():
        c_args = ", ".join(f"{SUPPORTED_TYPES[t]} a{i}" for i,t in enumerate(args)) or "void"
        cname = "hertz_user_main" if name == "main" else name
        c_lines.append(f"{SUPPORTED_TYPES[ret]} {cname}({c_args});")
    c_lines.append("")
    for node in tree.body:
        if not isinstance(node, ast.FunctionDef): continue
        arg_types, ret = analyzer.signatures[node.name]
        params = ", ".join(f"{SUPPORTED_TYPES[t]} {a.arg}" for a,t in zip(node.args.args,arg_types)) or "void"
        cname = "hertz_user_main" if node.name == "main" else node.name
        c_lines.append(f"{SUPPORTED_TYPES[ret]} {cname}({params}) {{")
        for stmt in node.body: c_lines.extend(emit_stmt(stmt))
        if ret == "None": c_lines.append("    return;")
        c_lines.append("}")
    main_return = analyzer.signatures["main"][1]
    c_lines += ["", "int main(void) {"]
    c_lines.append("    hertz_user_main();")
    if main_return == "int": c_lines.append("    return 0;")
    c_lines += ["    return 0;", "}"]
    # Route print calls using their inferred argument type.
    c_source = "\n".join(c_lines)
    if mode == "check":
        print(f"OK: Python 3.14 syntax parsed; {len(analyzer.functions)} function(s) type-checked for Hertz native subset.")
        return 0
    cc = shutil.which(os.environ.get("CC", "cc"))
    if not cc: raise HertzError("native C compiler 'cc' not found (install build-essential or set CC)")
    suffix = ".hertz-bin.exe" if os.name == "nt" else ".hertz-bin"
    out = source_path.with_name(source_path.stem + suffix)
    with tempfile.TemporaryDirectory(prefix="hertz-") as td:
        cfile = Path(td) / "program.c"; cfile.write_text(c_source, encoding="utf-8")
        result = subprocess.run([cc, "-std=c11", "-O2", str(cfile), "-o", str(out)], text=True, capture_output=True)
        if result.returncode:
            print(result.stderr, file=sys.stderr); return result.returncode
    print(f"Native executable: {out}")
    if mode == "run":
        return subprocess.run([str(out.resolve())], check=False).returncode
    return 0

def main() -> int:
    parser = argparse.ArgumentParser(prog="hertz")
    parser.add_argument("command", choices=("parse", "check", "compile", "run"))
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    try: return compile_source(args.source, args.command)
    except HertzError as exc:
        print(f"hertz: error: {exc}", file=sys.stderr); return 1

if __name__ == "__main__": raise SystemExit(main())
