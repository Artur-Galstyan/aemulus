from aemulus import SimServer
from aemulus.sim.v1.sim_connect import SimServiceASGIApplication

app = SimServiceASGIApplication(SimServer())
