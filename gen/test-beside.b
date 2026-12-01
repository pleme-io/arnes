use("tesuto", [:level])

def entries()
  [
    level(
      "*",
      :enforce,
      "a definition is reached by a test beside it; recorded debt may shrink, never grow"
    )
  ]
end

def recorded()
  unlines(
    [
      "untested: meirei 13",
      "untested: sanshou 2",
      "untested: teikyou 1",
      "untested: wariate 3",
      "unbranched: meirei 10",
      "unbranched: sanshou 2",
      "unbranched: teikyou 2",
      "unbranched: wariate 25",
      "unbranched: yarukoto 2"
    ]
  )
end

@doc """
policy: The policy `checks.test-beside` judges arnes's bidamas by (the Bluefile's `coverage("gen/test-beside.b")`), which `blue run gen/test-beside.b -- policy` prints: every package at enforce, no waiver, and the untested definitions and untaken arms the packages held when the gate first judged them, measured by `blue test --coverage` on 2026-12-01; an unbranched row is the larger of the darwin and Linux counts.

    policy[:recorded] == recorded #=> true
"""
def policy()
  {entries:, recorded:}
end

def main()
  if argv == ["policy"]
    write_stdout(json_stringify(policy))
  else
    raise(:usage, "blue run gen/test-beside.b -- policy")
  end
end
