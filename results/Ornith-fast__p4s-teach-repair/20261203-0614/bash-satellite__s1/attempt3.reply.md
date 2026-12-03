<tool_call>
<function=bash>
<parameter=command>
cat ./satellite.bats 2>&1 || echo "NOT FOUND"; ls -la
</parameter>
</function>
</tool_call>