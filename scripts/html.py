"""Bundle the decision report and interactive explorer into one offline file."""
from analyze import *
import subprocess
def selected(r):return r['session'] in ('selection','validation') and r['metric'] in names[:16]
def key(r):return (r['data'],r['lane'],r['metric'])
def numeric(r,*keys):return [float(r[k]) for k in keys]
def emit():
    pairs={key(r):numeric(r,'paired','low','high') for r in csv.DictReader(open(root/'contrasts.csv'))
           if selected(r) and r['reference']==r['lane'].split('/')[0]+'/rust'}
    rows=[]
    for r in csv.DictReader(open(root/'measurements.csv')):
        if selected(r):rows.append([*key(r),*numeric(r,'median','low','high'),*pairs.get(key(r),[1,1,1])])
    assert len(rows)==5*4*3*16
    data=dict(metrics=names[:16],units=dict(zip(names,units)),rows=rows)
    content=subprocess.check_output(['pandoc','-f','gfm','-t','html5','--wrap=none','REPORT.md'],text=True)
    content=content.replace('<table','<div class="scroll" tabindex="0" role="region" aria-label="Supporting measurements"><table').replace('</table>','</table></div>')
    text=Path('report/template.html').read_text()
    for tag,s in [('/*STYLE*/',Path('report/style.css').read_text()),('/*SCRIPT*/',Path('report/explore.js').read_text()),('/*DATA*/',json.dumps(data,separators=(',',':'))),('<!--REPORT-->',content)]:
        text=text.replace(tag,s)
    Path('index.html').write_text(text)
if __name__=='__main__':emit()
