from truth import *
from collections import Counter
import sys,os,ast
f=open(p/'issue-rows.out','w')
for group in ['neighbors-h','own-h']:
 for line in open(p/(group+'.out')):f.write(line)
f.close()
for group in ['own-h','small-h','neighbors-h']:
 bad=set()
 for l in open(p/(group+'-results.tsv')):
  row=l.strip().split('\t')
  if len(row)==7 and float(row[-1])>1.000001:bad.add(row[0])
 print(group,len(bad),sorted(bad))
for filename in ['height-h','issue-h','height-b','issue-b']:
 matched=0
 log={}
 for l in open(p/(filename+'.out')):
  if not l.startswith(('h:','b:')):continue
  tag,r=l.strip().split(' ',1);name=tag.split('@')[0].split(':')[-1];state=json.loads(r)
  if name.startswith(('saved','after')):
   target=name[6:]
   print('Reopen',tag,log[target]==state)
  elif ':a:' in tag:log[name]=state
for f in ['h','b']:
 for n in ('height100000000_13','height120000001_13','beside4_13_0.05999999'):
  print('Save',n,f,load(n)['items']==load(('saved' if n.startswith('height') else 'after')+f+n)['items'])
