from itertools import groupby, product

def runs(data):
    out = []
    for value in data:
        if out and out[-1][0] == value:
            out[-1] = (value, out[-1][1] + 1)
        else:
            out.append((value, 1))
    return out

def decode(pairs):
    return bytes(value for value, count in pairs for _ in range(count))

def check():
    cases = 0
    for n in range(8):
        for seq in product(b"abc", repeat=n):
            raw = bytes(seq)
            got = runs(raw)
            assert decode(got) == raw
            assert [(x, sum(1 for _ in g)) for x, g in groupby(raw)] == got
            assert all(k > 0 for _, k in got)
            assert all(a[0] != b[0] for a, b in zip(got, got[1:]))
            cases += 1
    assert cases == 3280
    witness = b"a"
    assert decode(runs(witness)[:-1]) != witness  # deliberately drop the final run
    print(f"property cases: {cases}")
    print("omitted-final-run witness: a")

if __name__ == "__main__":
    check()
