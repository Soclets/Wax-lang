static final double PI = 3.141592653589793;
static final double SOLAR_MASS = 4.0 * PI * PI;
static final double DAYS = 365.24;

static final class Body {
    double x, y, z, vx, vy, vz, mass;

    Body(double x, double y, double z, double vx, double vy, double vz, double mass) {
        this.x = x;
        this.y = y;
        this.z = z;
        this.vx = vx;
        this.vy = vy;
        this.vz = vz;
        this.mass = mass;
    }
}

static double energy(Body[] bodies) {
    double total = 0.0;
    for (int i = 0; i < bodies.length; i++) {
        Body body = bodies[i];
        total = total + 0.5 * body.mass * (body.vx * body.vx + body.vy * body.vy + body.vz * body.vz);
        for (int j = 0; j < bodies.length; j++) {
            if (j > i) {
                Body other = bodies[j];
                double dx = body.x - other.x;
                double dy = body.y - other.y;
                double dz = body.z - other.z;
                total = total - body.mass * other.mass / Math.sqrt(dx * dx + dy * dy + dz * dz);
            }
        }
    }
    return total;
}

static void advance(Body[] bodies, double dt) {
    int count = bodies.length;
    for (int i = 0; i < count; i++) {
        Body a = bodies[i];
        for (int j = i + 1; j < count; j++) {
            Body b = bodies[j];
            double dx = a.x - b.x;
            double dy = a.y - b.y;
            double dz = a.z - b.z;
            double distanceSquared = dx * dx + dy * dy + dz * dz;
            double mag = dt / (distanceSquared * Math.sqrt(distanceSquared));
            a.vx = a.vx - dx * b.mass * mag;
            a.vy = a.vy - dy * b.mass * mag;
            a.vz = a.vz - dz * b.mass * mag;
            b.vx = b.vx + dx * a.mass * mag;
            b.vy = b.vy + dy * a.mass * mag;
            b.vz = b.vz + dz * a.mass * mag;
        }
        a.x = a.x + dt * a.vx;
        a.y = a.y + dt * a.vy;
        a.z = a.z + dt * a.vz;
    }
}

static double run(long steps) {
    Body[] bodies = {
        new Body(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, SOLAR_MASS),
        new Body(4.84143144246472090, -1.16032004402742839, -0.103622044471123109,
            0.00166007664274403694 * DAYS, 0.00769901118419740425 * DAYS,
            -0.0000690460016972063023 * DAYS, 0.000954791938424326609 * SOLAR_MASS),
        new Body(8.34336671824457987, 4.12479856412430479, -0.403523417114321381,
            -0.00276742510726862411 * DAYS, 0.00499852801234917238 * DAYS,
            0.0000230417297573763929 * DAYS, 0.000285885980666130812 * SOLAR_MASS),
        new Body(12.8943695621391310, -15.1111514016986312, -0.223307578892655734,
            0.00296460137564761618 * DAYS, 0.00237847173959480950 * DAYS,
            -0.0000296589568540237556 * DAYS, 0.0000436624404335156298 * SOLAR_MASS),
        new Body(15.3796971148509165, -25.9193146099879641, 0.179258772950371181,
            0.00268067772490389322 * DAYS, 0.00162824170038242295 * DAYS,
            -0.0000951592254519715870 * DAYS, 0.0000515138902046611451 * SOLAR_MASS),
    };
    double px = 0.0, py = 0.0, pz = 0.0;
    for (Body body : bodies) {
        px = px + body.vx * body.mass;
        py = py + body.vy * body.mass;
        pz = pz + body.vz * body.mass;
    }
    Body sun = bodies[0];
    sun.vx = -px / SOLAR_MASS;
    sun.vy = -py / SOLAR_MASS;
    sun.vz = -pz / SOLAR_MASS;
    for (long step = 0; step < steps; step++) {
        advance(bodies, 0.01);
    }
    return energy(bodies);
}
