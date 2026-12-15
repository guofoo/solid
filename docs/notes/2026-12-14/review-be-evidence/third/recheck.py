from replay import reader, E
eq,g,u=reader(E/'grid2Trial'/'part.solid','gridReopen','Chamfer')
assert eq and 'uses its stored point' not in u
