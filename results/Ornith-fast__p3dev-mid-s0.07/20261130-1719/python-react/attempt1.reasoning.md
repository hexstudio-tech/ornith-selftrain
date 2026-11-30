Let me implement a reactive system.

Let me think about the design.

I'll use a topological sort approach.

Each cell has:
- value
- callbacks (for compute cells)

InputCell:
- name, value
- set_value

ComputeCell:
- name, inputs, compute_function
- value
- callbacks

The system:
- cells list
- dependencies graph

Let me write the code.

For topological sort:
- Build graph
- Process in order, updating values
- Compare with previous to trigger callbacks

Let me write it.