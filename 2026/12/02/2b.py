prog = input()
lost = max("rvbgyo".index(c) for c in "r" + prog)
dist = 6 * len(prog) - lost
print(dist)
