"""Re-run public repository metadata search. No credentials required."""
import subprocess,json,re
for author in ['AlexMikhalev','applied-knowledge-systems','terraphim']:
    for page in range(1,20):
        url=f'https://api.github.com/users/{author}/repos?per_page=100&page={page}'
        result=subprocess.run(['curl','-fsSL',url],capture_output=True)
        if result.returncode:print(url,result.stderr);break
        repos=json.loads(result.stdout)
        print(url,len(repos))
        for r in repos:
            if re.search('blood|rattle|goose|substrate|bench|cleverlang|aho-corasick|bplus',r['name']+' '+str(r['description']),re.I):
                print(r['html_url'],str(r['description'])[:150])
        if len(repos)<100:break
