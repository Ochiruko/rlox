import random


def generate_random_lox_code(num_lines):
    """Generates a string of random Lox code."""
    code = ""
    variables = set()

    for i in range(num_lines):
        line_type = random.choice(["var_decl", "fun_decl", "print", "if", "for"])

        if line_type == "var_decl":
            var_name = f"var_{len(variables)}"
            variables.add(var_name)
            value = random.choice(
                [
                    f"{random.randint(1, 1000)}",
                    f'"hello world {i}"',
                    "true",
                    "false",
                    "nil",
                ]
            )
            code += f"var {var_name} = {value};\n"

        elif (
            line_type == "fun_decl" and i < num_lines - 5
        ):  # Avoid functions at the very end
            func_name = f"func_{len(variables)}"
            param1 = f"p1_{i}"
            param2 = f"p2_{i}"
            code += f"fun {func_name}({param1}, {param2}) {{\n"
            code += f"  print {param1} + {param2};\n"
            code += "}\n"

        elif line_type == "print":
            if variables:
                printable = random.choice(list(variables))
                code += f"print {printable};\n"
            else:
                code += 'print "Starting up...";\n'

        elif line_type == "if":
            condition = random.choice(["true", "false"])
            code += f"if ({condition}) {{\n"
            code += f'  print "Inside if block {i}";\n'
            code += "}\n"

        elif line_type == "for":
            loop_var = f"i_{i}"
            code += f"for (var {loop_var} = 0; {loop_var} < {random.randint(2, 10)}; {loop_var} = {loop_var} + 1) {{\n"
            code += f"  print {loop_var};\n"
            code += "}\n"

    return code


# --- Main Execution ---
if __name__ == "__main__":
    # Set the desired number of lines for the generated file
    number_of_lines = 10000

    # Generate the code
    lox_code = generate_random_lox_code(number_of_lines)

    # Write the generated code to a .lox file
    file_name = "testfile.lox"
    with open(file_name, "w") as f:
        f.write(lox_code)

    print(
        f"Successfully generated a huge lox file named '{file_name}' with approximately {number_of_lines} lines."
    )
