from pathlib import Path
from statistics import median
import sys
a=[list(map(int,l.split()[1:])) for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith('clean ')]
print('frames',len(a), 'counts',a[-1][1:3])
last=[t[3]/1000 for t in a if t[0]>108 and t[1]==100]
if not last: last=[t[3]/1000 for t in a if t[0]>10 and t[1]==100]
if not last:last=[t[3]/1000 for t in a if t[1]==100]
assert len(last)>0
last.sort()
print('cleanup_us',sys.argv[2],len(last),median(last),last[int(len(last)*.95)])
