"""Small console view of absolute and paired estimates."""
import csv,sys
def summary(session,data):
    for line in csv.DictReader(open('results/measurements.csv')):
        if line['session']==session and line['data']==data:
            if line['metric']=='Build':print('\n'+line['lane'],end=' ')
            if line['metric'] in ['All stages','Process','RSS','Binary','Cycles','Instructions','IPC','Residual','All map','Range']:
                print(line['metric'],round(float(line['median']),3),end=' ')
    print()
def contrast(session,data,x,y):
    print(session,data,x,y)
    for line in csv.DictReader(open('results/contrasts.csv')):
        if (line['session'],line['data'],line['lane'],line['reference'])==(session,data,x,y):
            print(line['metric'],*(round(float(line[k]),3) if line[k] else '-' for k in ['paired','low','high','ratio_of_medians']))
if __name__=='__main__':
    (summary if len(sys.argv)==3 else contrast)(*sys.argv[1:])
