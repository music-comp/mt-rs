from fetch import fetch,O
import json,concurrent.futures
D=json.loads((O/'github-render-payload.json').read_text())['payload'];layout=D['codeViewBlobLayoutRoute'];raw=layout['blob']['rawBlobUrl'];paths=json.loads((O/'requested-routes.json').read_text())['paths'];calls=[('github-linked-raw',raw)]+[('github-navigation-'+str(i).zfill(2),'https://github.com/music-comp/mt-rs/blob/release/0.7.x/'+p)for i,p in enumerate(paths)if p!='docs/skills/library/SKILL.md']
with concurrent.futures.ThreadPoolExecutor(max_workers=4)as ex:list(ex.map(lambda a:fetch(*a),calls))
